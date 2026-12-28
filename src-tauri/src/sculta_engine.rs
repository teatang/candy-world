//! Sculta 无头 3D 建模引擎封装：
//! - 执行 Sculta-Pipe 脚本（支持超时保护与取消信号）
//! - 汇总多部件几何/拓扑指标（水密性、非流形边、体积、包围盒）
//! - 导出 GLB（用于 TresJS 实时预览）以及 GLTF/OBJ/STL/3MF/PLY/STEP 等常用格式
//! - 利用 Sculta 零 GPU 渲染器生成多视角 PNG（供支持视觉的 LLM 自检）

use crate::error::{AppError, AppResult};
use crate::models::ModelMetrics;
use sculta_core::{MeshInvariants, Scene, Unit};
use sculta_lang::{eval_script_with_unit, Dialect};
use std::collections::BTreeMap;
use std::time::Duration;
use tokio_util::sync::CancellationToken;

/// 前端支持的常用导出格式列表
pub const SUPPORTED_EXPORT_FORMATS: &[&str] = &["glb", "gltf", "obj", "stl", "3mf", "ply", "step"];

/// 单次建模执行产物（同时保留 GLB 字节与 Scene 供后续导出或渲染）
pub struct EvalOutput {
    pub scene: Scene,
    pub metrics: ModelMetrics,
    pub glb_bytes: Vec<u8>,
}

/// 解析单位字符串为 Sculta `Unit`
pub fn parse_unit(raw: &str) -> Unit {
    match raw.trim().to_lowercase().as_str() {
        "m" | "meter" => Unit::Meter,
        "cm" | "centimeter" => Unit::Centimeter,
        "in" | "inch" => Unit::Inch,
        _ => Unit::Millimeter,
    }
}

/// 校验导出格式是否受支持并返回归一化后的小写扩展名
pub fn normalize_export_format(format: &str) -> AppResult<&'static str> {
    let lower = format.trim().trim_start_matches('.').to_lowercase();
    match lower.as_str() {
        "glb" => Ok("glb"),
        "gltf" => Ok("gltf"),
        "obj" => Ok("obj"),
        "stl" => Ok("stl"),
        "3mf" => Ok("3mf"),
        "ply" => Ok("ply"),
        "step" | "stp" => Ok("step"),
        other => Err(AppError::Validation(format!(
            "不支持的导出格式 '{other}'，当前支持: {}",
            SUPPORTED_EXPORT_FORMATS.join(", ")
        ))),
    }
}

/// 同步执行 Sculta-Pipe 脚本并生成 GLB 预览字节与几何指标
pub fn eval_sculta_sync(
    code: &str,
    default_unit: &str,
    strict_manifold: bool,
) -> AppResult<EvalOutput> {
    if code.trim().is_empty() {
        return Err(AppError::Validation(
            "Sculta-Pipe 建模代码不能为空".to_string(),
        ));
    }

    let mut scene = Scene::new();
    scene.strict_manifold = strict_manifold;
    // 禁用本地任意文件系统导入，保证 Agent 与用户脚本执行沙箱安全
    scene.allow_fs_import = false;

    let unit = parse_unit(default_unit);
    let obs = eval_script_with_unit(&mut scene, Dialect::Pipe, code, Some(unit))
        .map_err(AppError::Sculta)?;

    if scene.part_names().is_empty() {
        return Err(AppError::Sculta(
            "脚本执行成功但未生成任何命名 3D 部件，请使用 `name = box(...)` 形式赋值给部件变量"
                .to_string(),
        ));
    }

    let invariants = scene.invariants_map();
    let metrics = aggregate_metrics(&invariants, &obs.text, obs.elapsed_ms, obs.warnings);
    let glb_bytes = scene
        .export_scene_glb_bytes(true)
        .map_err(|e| AppError::Sculta(format!("生成 GLB 预览失败: {e}")))?;

    Ok(EvalOutput {
        scene,
        metrics,
        glb_bytes,
    })
}

/// 带超时保护和取消令牌的异步 Sculta-Pipe 执行封装
pub async fn eval_sculta_async(
    code: String,
    default_unit: String,
    strict_manifold: bool,
    timeout_secs: u64,
    cancel_token: Option<CancellationToken>,
) -> AppResult<EvalOutput> {
    let join_handle = tokio::task::spawn_blocking(move || {
        eval_sculta_sync(&code, &default_unit, strict_manifold)
    });

    let timeout_dur = Duration::from_secs(timeout_secs.clamp(5, 120));

    match cancel_token {
        Some(token) => {
            tokio::select! {
                _ = token.cancelled() => {
                    Err(AppError::CancelledOrTimeout("用户已手动取消建模任务".to_string()))
                }
                res = tokio::time::timeout(timeout_dur, join_handle) => {
                    match res {
                        Ok(joined) => joined.map_err(|e| AppError::Internal(format!("建模线程异常: {e}")))?,
                        Err(_) => Err(AppError::CancelledOrTimeout(format!("建模执行超过 {timeout_secs} 秒超时限制"))),
                    }
                }
            }
        }
        None => match tokio::time::timeout(timeout_dur, join_handle).await {
            Ok(joined) => joined.map_err(|e| AppError::Internal(format!("建模线程异常: {e}")))?,
            Err(_) => Err(AppError::CancelledOrTimeout(format!(
                "建模执行超过 {timeout_secs} 秒超时限制"
            ))),
        },
    }
}

/// 将 Sculta-Pipe 脚本直接导出为目标 3D 格式字节数组
pub fn export_code_to_format_sync(
    code: &str,
    format: &str,
    default_unit: &str,
    strict_manifold: bool,
) -> AppResult<Vec<u8>> {
    let ext = normalize_export_format(format)?;
    let mut scene = Scene::new();
    scene.strict_manifold = strict_manifold;
    scene.allow_fs_import = false;
    let unit = parse_unit(default_unit);
    eval_script_with_unit(&mut scene, Dialect::Pipe, code, Some(unit)).map_err(AppError::Sculta)?;
    scene
        .export_scene_bytes(ext)
        .map_err(|e| AppError::Sculta(format!("导出 {ext} 失败: {e}")))
}

/// 使用 Sculta 零 GPU 渲染器生成 2x2 多视角 PNG 预览（供 Vision LLM 自检）
pub fn render_multiview_png_sync(scene: &Scene, size: usize) -> AppResult<Vec<u8>> {
    let clamped = size.clamp(256, 1024);
    scene
        .render_preview_scene_bytes(clamped)
        .map_err(|e| AppError::Sculta(format!("渲染多视角预览图失败: {e}")))
}

/// 汇总场景中全部部件的拓扑与几何指标
pub fn aggregate_metrics(
    parts: &BTreeMap<String, MeshInvariants>,
    observation_text: &str,
    elapsed_ms: f64,
    warnings: Vec<String>,
) -> ModelMetrics {
    if parts.is_empty() {
        return ModelMetrics {
            part_count: 0,
            verts: 0,
            faces: 0,
            tris: 0,
            watertight: false,
            non_manifold_edges: 0,
            boundary_edges: 0,
            volume: 0.0,
            surface_area: 0.0,
            bbox_size: [0.0, 0.0, 0.0],
            bbox_min: [0.0, 0.0, 0.0],
            bbox_max: [0.0, 0.0, 0.0],
            observation_text: observation_text.to_string(),
            elapsed_ms,
            warnings,
        };
    }

    let mut verts = 0usize;
    let mut faces = 0usize;
    let mut tris = 0usize;
    let mut watertight = true;
    let mut non_manifold_edges = 0usize;
    let mut boundary_edges = 0usize;
    let mut volume = 0.0f64;
    let mut surface_area = 0.0f64;
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];

    for inv in parts.values() {
        verts += inv.verts;
        faces += inv.faces;
        tris += inv.tris;
        watertight &= inv.watertight;
        non_manifold_edges += inv.non_manifold_edges;
        boundary_edges += inv.boundary_edges;
        volume += inv.volume.abs();
        surface_area += inv.surface_area;
        for i in 0..3 {
            min[i] = min[i].min(inv.bbox_min[i]);
            max[i] = max[i].max(inv.bbox_max[i]);
        }
    }

    let size = [
        (max[0] - min[0]).max(0.0),
        (max[1] - min[1]).max(0.0),
        (max[2] - min[2]).max(0.0),
    ];

    ModelMetrics {
        part_count: parts.len(),
        verts,
        faces,
        tris,
        watertight,
        non_manifold_edges,
        boundary_edges,
        volume,
        surface_area,
        bbox_size: size,
        bbox_min: min,
        bbox_max: max,
        observation_text: observation_text.to_string(),
        elapsed_ms,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::templates::builtin_templates;

    #[test]
    fn normalize_export_format_accepts_supported_and_rejects_unknown() {
        assert_eq!(normalize_export_format(".GLB").unwrap(), "glb");
        assert_eq!(normalize_export_format("stp").unwrap(), "step");
        assert_eq!(normalize_export_format("3mf").unwrap(), "3mf");
        assert!(normalize_export_format("fbx").is_err());
    }

    #[test]
    fn eval_sculta_builds_valid_cube_and_exports_all_formats() {
        let code = "cube = box(20, 20, 20) | bevel(vertical, 2, segs=2)";
        let out = eval_sculta_sync(code, "mm", true).expect("基础立方体建模应成功");
        assert!(out.metrics.watertight);
        assert_eq!(out.metrics.part_count, 1);
        assert!(out.glb_bytes.starts_with(b"glTF"), "GLB 头部魔数应为 glTF");

        for fmt in SUPPORTED_EXPORT_FORMATS {
            let bytes = out
                .scene
                .export_scene_bytes(fmt)
                .unwrap_or_else(|e| panic!("导出格式 {fmt} 失败: {e}"));
            assert!(!bytes.is_empty(), "导出格式 {fmt} 结果不应为空");
        }
    }

    #[test]
    fn render_multiview_png_produces_png_signature() {
        let out = eval_sculta_sync("p = sphere(12, segs=24, rings=12)", "mm", true)
            .expect("球体建模应成功");
        let png = render_multiview_png_sync(&out.scene, 256).expect("渲染 PNG 应成功");
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));
    }

    #[test]
    fn all_builtin_templates_evaluate_cleanly() {
        for tpl in builtin_templates() {
            let res = eval_sculta_sync(&tpl.code, "mm", false);
            assert!(
                res.is_ok(),
                "内置模板 '{}' 执行失败: {:?}",
                tpl.id,
                res.err()
            );
        }
    }

    #[test]
    fn empty_script_and_no_part_script_return_error() {
        assert!(eval_sculta_sync("   ", "mm", true).is_err());
        assert!(eval_sculta_sync("x = 1 + 2", "mm", true).is_err());
    }
}
