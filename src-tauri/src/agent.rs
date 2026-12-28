//! 闭环 AI 3D 建模 Agent 编排器：
//! - 向 LLM 暴露 Sculta-Pipe 语法规范与工具定义（`eval_sculta` / `inspect_model` / `render_preview` / `rollback_version`）
//! - 每次工具调用都实时通过事件回调推送进度，支持用户随时取消
//! - 遇到 Sculta 语法错误或非流形问题时，将错误详情回传 LLM 自动修正重试

use crate::error::{AppError, AppResult};
use crate::llm::{chat_completion, LlmMessage, LlmToolCall, LlmToolSpec};
use crate::models::{
    AgentSettings, AgentStepRecord, EvalResultPayload, LlmProviderConfig, ModelMetrics,
    ModelVersion,
};
use crate::sculta_engine::{eval_sculta_async, render_multiview_png_sync};
use base64::engine::general_purpose::STANDARD as BASE64_STD;
use base64::Engine;
use sculta_core::Scene;
use sculta_lang::SPEC_PIPE;
use serde_json::{json, Value};
use std::time::Instant;
use tokio_util::sync::CancellationToken;

/// 构造 Agent 可调用的工具列表
pub fn build_agent_tools(allow_vision_preview: bool) -> Vec<LlmToolSpec> {
    let mut tools = vec![
        LlmToolSpec {
            name: "eval_sculta".to_string(),
            description: "执行 Sculta-Pipe 3D 建模脚本，校验水密流形，生成 GLB 预览并保存版本快照。".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "code": {
                        "type": "string",
                        "description": "完整的 Sculta-Pipe 建模脚本，需为最终部件赋值并建议使用 mat() 设置糖果质感颜色。"
                    },
                    "summary": {
                        "type": "string",
                        "description": "本版本的简短中文摘要（如“生成带草莓糖霜的甜甜圈”）。"
                    }
                },
                "required": ["code", "summary"]
            }),
        },
        LlmToolSpec {
            name: "inspect_model".to_string(),
            description: "查看当前最新模型的几何与拓扑指标（部件数、顶点数、面数、水密性、非流形边、包围盒尺寸、体积）。".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {}
            }),
        },
        LlmToolSpec {
            name: "rollback_version".to_string(),
            description: "回滚到上一个可用模型版本（当最新修改破坏了造型或流形时使用）。".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {}
            }),
        },
    ];

    if allow_vision_preview {
        tools.push(LlmToolSpec {
            name: "render_preview".to_string(),
            description: "使用 Sculta 零 GPU 渲染器生成当前模型的 2x2 多视角 PNG 预览图，供视觉审查比例、接触与细节。".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {}
            }),
        });
    }

    tools
}

/// 构造系统提示词（嵌入 Sculta-Pipe 精简语法规范，提高一次性生成成功率）
pub fn build_system_prompt(settings: &AgentSettings, current_code: &str) -> String {
    let current_section = if current_code.trim().is_empty() {
        "当前项目尚未包含任何建模代码。".to_string()
    } else {
        format!("当前项目已有的 Sculta-Pipe 代码：\n```\n{current_code}\n```")
    };

    format!(
        r#"你是 **Candy World（糖果世界）** 的专业 3D 建模 AI Agent，使用纯 Rust 建模引擎 **Sculta（Sculta-Pipe 语言）** 生成高质量、水密流形（watertight）的 3D 模型。

核心准则：
1. 默认单位：`{unit}`，请在脚本开头使用 `units("{unit}")`。
2. 每个需要保留并导出的部件必须赋值到非下划线开头的变量名（如 `body = ...`）。
3. 尽可能使用 `mat(name, color=(r,g,b), roughness=..., metallic=...)` 给模型配色，呈现美观清晰的糖果质感（r,g,b 范围 0~1）。
4. 务必调用 `eval_sculta` 工具真正执行建模并校验结果；若报错或非流形，请仔细阅读错误提示并修正代码后重试。
5. 建模完成且指标正常后，用简洁友好的中文向用户说明最终造型、尺寸与部件组成。

{current_section}

Sculta-Pipe 官方精简参考：
{SPEC_PIPE}
"#,
        unit = settings.default_unit,
    )
}

/// Agent 单次运行的输出汇总
pub struct AgentRunOutput {
    pub assistant_reply: String,
    pub steps: Vec<AgentStepRecord>,
    pub latest_eval: Option<EvalResultPayload>,
}

/// 运行闭环 AI 建模 Agent，通过回调将步骤与版本更新实时推送到上层（Tauri Event）
#[allow(clippy::too_many_arguments)]
pub async fn run_modeling_agent<SaveVer, EmitStep, EmitVer>(
    provider: &LlmProviderConfig,
    api_key: Option<&str>,
    settings: &AgentSettings,
    user_prompt: &str,
    history: &[LlmMessage],
    initial_code: &str,
    initial_version: Option<ModelVersion>,
    cancel_token: CancellationToken,
    mut save_version: SaveVer,
    mut emit_step: EmitStep,
    mut emit_version: EmitVer,
) -> AppResult<AgentRunOutput>
where
    SaveVer: FnMut(&str, &str, &ModelMetrics, &[u8]) -> AppResult<ModelVersion>,
    EmitStep: FnMut(AgentStepRecord),
    EmitVer: FnMut(EvalResultPayload),
{
    let allow_vision = settings.enable_vision_review && provider.supports_vision;
    let tools = build_agent_tools(allow_vision);
    let system_prompt = build_system_prompt(settings, initial_code);

    let mut messages = history.to_vec();
    messages.push(LlmMessage::user(user_prompt));

    let mut steps = Vec::new();
    let mut step_index = 0usize;
    let mut latest_scene: Option<Scene> = None;
    let mut latest_metrics: Option<ModelMetrics> =
        initial_version.as_ref().map(|v| v.metrics.clone());
    let mut version_stack: Vec<ModelVersion> = initial_version.into_iter().collect();
    let mut latest_eval: Option<EvalResultPayload> = None;

    let max_turns = settings.max_retries.saturating_add(2).clamp(2, 12) as usize;
    let mut final_reply = String::new();

    for turn in 0..max_turns {
        if cancel_token.is_cancelled() {
            return Err(AppError::CancelledOrTimeout("用户已取消生成".to_string()));
        }

        let turn_start = Instant::now();
        let response = tokio::select! {
            _ = cancel_token.cancelled() => {
                return Err(AppError::CancelledOrTimeout("用户已取消生成".to_string()));
            }
            res = chat_completion(provider, api_key, &system_prompt, &messages, &tools) => res?
        };
        let llm_ms = turn_start.elapsed().as_millis() as u64;

        if !response.text.trim().is_empty() {
            step_index += 1;
            let rec = AgentStepRecord {
                index: step_index,
                kind: "thinking".to_string(),
                tool_name: None,
                title: format!("第 {} 轮推理", turn + 1),
                detail: response.text.trim().to_string(),
                duration_ms: Some(llm_ms),
                ok: true,
            };
            emit_step(rec.clone());
            steps.push(rec);
        }

        // 若模型不再发起工具调用，则结束本轮 Agent 循环
        if response.tool_calls.is_empty() {
            final_reply = if response.text.trim().is_empty() {
                "已完成建模处理。".to_string()
            } else {
                response.text.trim().to_string()
            };
            break;
        }

        messages.push(LlmMessage {
            role: "assistant".to_string(),
            content: response.text.clone(),
            image_png_base64: None,
            tool_calls: response.tool_calls.clone(),
            tool_call_id: None,
            tool_name: None,
        });

        let mut pending_vision_png: Option<String> = None;

        for call in response.tool_calls {
            let (result_text, ok, maybe_png) = execute_tool_call(
                &call,
                settings,
                &cancel_token,
                &mut latest_scene,
                &mut latest_metrics,
                &mut version_stack,
                &mut latest_eval,
                &mut step_index,
                &mut steps,
                &mut save_version,
                &mut emit_step,
                &mut emit_version,
            )
            .await?;

            if maybe_png.is_some() {
                pending_vision_png = maybe_png;
            }

            let _ = ok;
            messages.push(LlmMessage::tool_result(call.id, call.name, result_text));
        }

        // 若触发了 render_preview 且配置支持 Vision，则在下一轮附加多视角 PNG 给模型自检
        if let Some(png_b64) = pending_vision_png {
            messages.push(LlmMessage::user_with_image(
                "这是当前模型的 2x2 多视角渲染预览图，请检查比例、对称性与细节是否合理；如满意请总结回复，否则请继续调用 eval_sculta 优化。",
                png_b64,
            ));
        }
    }

    if final_reply.is_empty() {
        final_reply = if let Some(eval) = &latest_eval {
            format!(
                "已生成模型版本 v{}（部件数 {}，面数 {}，水密：{}）。",
                eval.version.version_number,
                eval.version.metrics.part_count,
                eval.version.metrics.faces,
                if eval.version.metrics.watertight {
                    "是"
                } else {
                    "否"
                }
            )
        } else {
            "达到最大迭代轮数，请尝试更具体地描述模型尺寸与结构。".to_string()
        };
    }

    step_index += 1;
    let done_step = AgentStepRecord {
        index: step_index,
        kind: "completed".to_string(),
        tool_name: None,
        title: "建模任务完成".to_string(),
        detail: final_reply.clone(),
        duration_ms: None,
        ok: true,
    };
    emit_step(done_step.clone());
    steps.push(done_step);

    Ok(AgentRunOutput {
        assistant_reply: final_reply,
        steps,
        latest_eval,
    })
}

/// 执行单个 Agent 工具调用
#[allow(clippy::too_many_arguments)]
async fn execute_tool_call<SaveVer, EmitStep, EmitVer>(
    call: &LlmToolCall,
    settings: &AgentSettings,
    cancel_token: &CancellationToken,
    latest_scene: &mut Option<Scene>,
    latest_metrics: &mut Option<ModelMetrics>,
    version_stack: &mut Vec<ModelVersion>,
    latest_eval: &mut Option<EvalResultPayload>,
    step_index: &mut usize,
    steps: &mut Vec<AgentStepRecord>,
    save_version: &mut SaveVer,
    emit_step: &mut EmitStep,
    emit_version: &mut EmitVer,
) -> AppResult<(String, bool, Option<String>)>
where
    SaveVer: FnMut(&str, &str, &ModelMetrics, &[u8]) -> AppResult<ModelVersion>,
    EmitStep: FnMut(AgentStepRecord),
    EmitVer: FnMut(EvalResultPayload),
{
    let t0 = Instant::now();
    match call.name.as_str() {
        "eval_sculta" => {
            let code = call
                .arguments
                .get("code")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let summary = call
                .arguments
                .get("summary")
                .and_then(Value::as_str)
                .unwrap_or("AI 生成模型")
                .to_string();

            *step_index += 1;
            let call_step = AgentStepRecord {
                index: *step_index,
                kind: "tool_call".to_string(),
                tool_name: Some("eval_sculta".to_string()),
                title: format!("执行建模：{summary}"),
                detail: code.clone(),
                duration_ms: None,
                ok: true,
            };
            emit_step(call_step.clone());
            steps.push(call_step);

            match eval_sculta_async(
                code.clone(),
                settings.default_unit.clone(),
                settings.strict_manifold,
                settings.eval_timeout_secs,
                Some(cancel_token.clone()),
            )
            .await
            {
                Ok(out) => {
                    let version = save_version(&summary, &code, &out.metrics, &out.glb_bytes)?;
                    let payload = EvalResultPayload {
                        version: version.clone(),
                        glb_base64: BASE64_STD.encode(&out.glb_bytes),
                    };
                    let ms = t0.elapsed().as_millis() as u64;
                    let msg = format!(
                        "执行成功：版本 v{}，部件 {} 个，顶点 {}，面 {}，水密={}，尺寸=[{:.1}, {:.1}, {:.1}]",
                        version.version_number,
                        out.metrics.part_count,
                        out.metrics.verts,
                        out.metrics.faces,
                        out.metrics.watertight,
                        out.metrics.bbox_size[0],
                        out.metrics.bbox_size[1],
                        out.metrics.bbox_size[2]
                    );
                    *latest_scene = Some(out.scene);
                    *latest_metrics = Some(out.metrics.clone());
                    version_stack.push(version);
                    *latest_eval = Some(payload.clone());
                    emit_version(payload);

                    *step_index += 1;
                    let res_step = AgentStepRecord {
                        index: *step_index,
                        kind: "tool_result".to_string(),
                        tool_name: Some("eval_sculta".to_string()),
                        title: "建模校验通过".to_string(),
                        detail: msg.clone(),
                        duration_ms: Some(ms),
                        ok: true,
                    };
                    emit_step(res_step.clone());
                    steps.push(res_step);
                    Ok((
                        format!("{msg}\n{}", out.metrics.observation_text),
                        true,
                        None,
                    ))
                }
                Err(AppError::CancelledOrTimeout(e)) => Err(AppError::CancelledOrTimeout(e)),
                Err(err) => {
                    let ms = t0.elapsed().as_millis() as u64;
                    let err_text = format!("建模失败，请修复后重试：{err}");
                    *step_index += 1;
                    let err_step = AgentStepRecord {
                        index: *step_index,
                        kind: "error".to_string(),
                        tool_name: Some("eval_sculta".to_string()),
                        title: "建模校验未通过，准备修正".to_string(),
                        detail: err_text.clone(),
                        duration_ms: Some(ms),
                        ok: false,
                    };
                    emit_step(err_step.clone());
                    steps.push(err_step);
                    Ok((err_text, false, None))
                }
            }
        }
        "inspect_model" => {
            let text = match latest_metrics {
                Some(m) => {
                    serde_json::to_string_pretty(m).unwrap_or_else(|_| m.observation_text.clone())
                }
                None => "当前尚无已生成的模型。".to_string(),
            };
            *step_index += 1;
            let rec = AgentStepRecord {
                index: *step_index,
                kind: "tool_result".to_string(),
                tool_name: Some("inspect_model".to_string()),
                title: "检查模型几何指标".to_string(),
                detail: text.clone(),
                duration_ms: Some(t0.elapsed().as_millis() as u64),
                ok: true,
            };
            emit_step(rec.clone());
            steps.push(rec);
            Ok((text, true, None))
        }
        "render_preview" => {
            if let Some(scene) = latest_scene.as_ref() {
                match render_multiview_png_sync(scene, 512) {
                    Ok(png_bytes) => {
                        let b64 = BASE64_STD.encode(png_bytes);
                        *step_index += 1;
                        let rec = AgentStepRecord {
                            index: *step_index,
                            kind: "vision_review".to_string(),
                            tool_name: Some("render_preview".to_string()),
                            title: "渲染多视角预览图用于视觉自检".to_string(),
                            detail: "已生成 512x512 的 2x2 多视角 PNG".to_string(),
                            duration_ms: Some(t0.elapsed().as_millis() as u64),
                            ok: true,
                        };
                        emit_step(rec.clone());
                        steps.push(rec);
                        Ok((
                            "多视角预览图已生成，请根据随附图片进行视觉审查。".to_string(),
                            true,
                            Some(b64),
                        ))
                    }
                    Err(e) => Ok((format!("渲染预览失败: {e}"), false, None)),
                }
            } else {
                Ok((
                    "当前没有可渲染的场景，请先调用 eval_sculta 生成模型。".to_string(),
                    false,
                    None,
                ))
            }
        }
        "rollback_version" => {
            if version_stack.len() > 1 {
                version_stack.pop();
                let prev = version_stack.last().cloned();
                if let Some(v) = prev {
                    *latest_metrics = Some(v.metrics.clone());
                    let msg = format!("已回滚到版本 v{}：{}", v.version_number, v.summary);
                    *step_index += 1;
                    let rec = AgentStepRecord {
                        index: *step_index,
                        kind: "tool_result".to_string(),
                        tool_name: Some("rollback_version".to_string()),
                        title: "回滚历史版本".to_string(),
                        detail: msg.clone(),
                        duration_ms: Some(t0.elapsed().as_millis() as u64),
                        ok: true,
                    };
                    emit_step(rec.clone());
                    steps.push(rec);
                    return Ok((msg, true, None));
                }
            }
            Ok(("没有更早的历史版本可供回滚。".to_string(), false, None))
        }
        other => Ok((format!("未知工具: {other}"), false, None)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_agent_tools_includes_vision_tool_only_when_enabled() {
        let base_tools = build_agent_tools(false);
        assert!(base_tools.iter().any(|t| t.name == "eval_sculta"));
        assert!(!base_tools.iter().any(|t| t.name == "render_preview"));

        let vision_tools = build_agent_tools(true);
        assert!(vision_tools.iter().any(|t| t.name == "render_preview"));
    }

    #[test]
    fn system_prompt_contains_unit_and_sculta_spec() {
        let settings = AgentSettings {
            default_unit: "mm".to_string(),
            ..AgentSettings::default()
        };
        let prompt = build_system_prompt(&settings, "box(10, 10, 10)");
        assert!(prompt.contains("units(\"mm\")"));
        assert!(prompt.contains("box(10, 10, 10)"));
        assert!(prompt.contains("Sculta-Pipe"));
    }
}
