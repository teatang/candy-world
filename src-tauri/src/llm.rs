//! 统一多平台 LLM 客户端适配器：
//! 支持 OpenAI 兼容协议（OpenAI / DeepSeek / 通义千问 / 智谱 / Moonshot / 硅基流动 / Ollama / LM Studio 等）、
//! Anthropic Claude Messages API 以及 Google Gemini GenerateContent API。

use crate::error::{AppError, AppResult};
use crate::models::{LlmProtocol, LlmProviderConfig};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

/// 统一的 Agent 对话消息结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmMessage {
    /// user / assistant / tool
    pub role: String,
    pub content: String,
    /// 可选的 PNG 图片 Base64（仅在 Vision 自检时附带）
    pub image_png_base64: Option<String>,
    /// Assistant 发起的工具调用
    pub tool_calls: Vec<LlmToolCall>,
    /// Tool 返回对应的调用 ID
    pub tool_call_id: Option<String>,
    /// Tool 名称（Gemini / Anthropic 映射需要）
    pub tool_name: Option<String>,
}

impl LlmMessage {
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".to_string(),
            content: content.into(),
            image_png_base64: None,
            tool_calls: vec![],
            tool_call_id: None,
            tool_name: None,
        }
    }

    pub fn user_with_image(content: impl Into<String>, png_base64: String) -> Self {
        Self {
            role: "user".to_string(),
            content: content.into(),
            image_png_base64: Some(png_base64),
            tool_calls: vec![],
            tool_call_id: None,
            tool_name: None,
        }
    }

    pub fn assistant_text(content: impl Into<String>) -> Self {
        Self {
            role: "assistant".to_string(),
            content: content.into(),
            image_png_base64: None,
            tool_calls: vec![],
            tool_call_id: None,
            tool_name: None,
        }
    }

    pub fn tool_result(call_id: String, tool_name: String, content: String) -> Self {
        Self {
            role: "tool".to_string(),
            content,
            image_png_base64: None,
            tool_calls: vec![],
            tool_call_id: Some(call_id),
            tool_name: Some(tool_name),
        }
    }
}

/// 统一的工具调用请求
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LlmToolCall {
    pub id: String,
    pub name: String,
    pub arguments: Value,
}

/// 统一的工具声明（JSON Schema）
#[derive(Debug, Clone)]
pub struct LlmToolSpec {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

/// 统一的 LLM 单轮响应
#[derive(Debug, Clone)]
pub struct LlmTurnResponse {
    pub text: String,
    pub tool_calls: Vec<LlmToolCall>,
}

/// 构造默认 HTTP 客户端
fn build_client() -> AppResult<Client> {
    Client::builder()
        .timeout(Duration::from_secs(90))
        .build()
        .map_err(|e| AppError::Llm(format!("创建 HTTP 客户端失败: {e}")))
}

/// 发起一轮支持工具调用的 LLM 对话请求
pub async fn chat_completion(
    config: &LlmProviderConfig,
    api_key: Option<&str>,
    system_prompt: &str,
    messages: &[LlmMessage],
    tools: &[LlmToolSpec],
) -> AppResult<LlmTurnResponse> {
    let client = build_client()?;
    match config.protocol {
        LlmProtocol::OpenaiCompatible => {
            call_openai_compatible(&client, config, api_key, system_prompt, messages, tools).await
        }
        LlmProtocol::Anthropic => {
            call_anthropic(&client, config, api_key, system_prompt, messages, tools).await
        }
        LlmProtocol::Gemini => {
            call_gemini(&client, config, api_key, system_prompt, messages, tools).await
        }
    }
}

/// 测试 LLM 配置连通性（发送一条极短 ping 消息）
pub async fn test_connection(
    config: &LlmProviderConfig,
    api_key: Option<&str>,
) -> AppResult<String> {
    let messages = vec![LlmMessage::user("请只回复 OK")];
    let resp = chat_completion(
        config,
        api_key,
        "你是一个连通性测试助手，请用最简短的方式回复 OK。",
        &messages,
        &[],
    )
    .await?;
    let trimmed = resp.text.trim();
    if trimmed.is_empty() {
        Ok("连接成功（模型返回空文本）".to_string())
    } else {
        Ok(format!("连接成功，模型回复：{trimmed}"))
    }
}

// ====================== OpenAI 兼容协议 ======================

pub fn build_openai_url(base_url: &str) -> String {
    let clean = base_url.trim().trim_end_matches('/');
    if clean.ends_with("/chat/completions") {
        clean.to_string()
    } else {
        format!("{clean}/chat/completions")
    }
}

pub fn build_openai_payload(
    config: &LlmProviderConfig,
    system_prompt: &str,
    messages: &[LlmMessage],
    tools: &[LlmToolSpec],
) -> Value {
    let mut api_messages = vec![json!({
        "role": "system",
        "content": system_prompt,
    })];

    for msg in messages {
        match msg.role.as_str() {
            "user" => {
                if let Some(png_b64) = &msg.image_png_base64 {
                    api_messages.push(json!({
                        "role": "user",
                        "content": [
                            { "type": "text", "text": msg.content },
                            {
                                "type": "image_url",
                                "image_url": { "url": format!("data:image/png;base64,{png_b64}") }
                            }
                        ]
                    }));
                } else {
                    api_messages.push(json!({
                        "role": "user",
                        "content": msg.content,
                    }));
                }
            }
            "assistant" => {
                if msg.tool_calls.is_empty() {
                    api_messages.push(json!({
                        "role": "assistant",
                        "content": msg.content,
                    }));
                } else {
                    let calls: Vec<Value> = msg
                        .tool_calls
                        .iter()
                        .map(|c| {
                            json!({
                                "id": c.id,
                                "type": "function",
                                "function": {
                                    "name": c.name,
                                    "arguments": serde_json::to_string(&c.arguments).unwrap_or_else(|_| "{}".to_string()),
                                }
                            })
                        })
                        .collect();
                    api_messages.push(json!({
                        "role": "assistant",
                        "content": if msg.content.is_empty() { Value::Null } else { json!(msg.content) },
                        "tool_calls": calls,
                    }));
                }
            }
            "tool" => {
                api_messages.push(json!({
                    "role": "tool",
                    "tool_call_id": msg.tool_call_id.clone().unwrap_or_default(),
                    "content": msg.content,
                }));
            }
            _ => {}
        }
    }

    let mut payload = json!({
        "model": config.model,
        "messages": api_messages,
        "temperature": config.temperature,
        "max_tokens": config.max_tokens,
    });

    if !tools.is_empty() {
        let tool_defs: Vec<Value> = tools
            .iter()
            .map(|t| {
                json!({
                    "type": "function",
                    "function": {
                        "name": t.name,
                        "description": t.description,
                        "parameters": t.parameters,
                    }
                })
            })
            .collect();
        payload["tools"] = Value::Array(tool_defs);
        payload["tool_choice"] = json!("auto");
    }

    payload
}

pub fn parse_openai_response(body: &Value) -> AppResult<LlmTurnResponse> {
    let message = body
        .pointer("/choices/0/message")
        .ok_or_else(|| AppError::Llm(format!("OpenAI 响应缺少 choices[0].message: {body}")))?;

    let text = message
        .get("content")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let mut tool_calls = Vec::new();
    if let Some(arr) = message.get("tool_calls").and_then(|v| v.as_array()) {
        for (idx, item) in arr.iter().enumerate() {
            let id = item
                .get("id")
                .and_then(|v| v.as_str())
                .map(str::to_string)
                .unwrap_or_else(|| format!("call_{idx}"));
            let name = item
                .pointer("/function/name")
                .and_then(|v| v.as_str())
                .ok_or_else(|| AppError::Llm("工具调用缺少 function.name".to_string()))?
                .to_string();
            let args_raw = item
                .pointer("/function/arguments")
                .and_then(|v| v.as_str())
                .unwrap_or("{}");
            let arguments: Value = serde_json::from_str(args_raw).unwrap_or_else(|_| json!({}));
            tool_calls.push(LlmToolCall {
                id,
                name,
                arguments,
            });
        }
    }

    Ok(LlmTurnResponse { text, tool_calls })
}

async fn call_openai_compatible(
    client: &Client,
    config: &LlmProviderConfig,
    api_key: Option<&str>,
    system_prompt: &str,
    messages: &[LlmMessage],
    tools: &[LlmToolSpec],
) -> AppResult<LlmTurnResponse> {
    let url = build_openai_url(&config.base_url);
    let payload = build_openai_payload(config, system_prompt, messages, tools);
    let mut req = client.post(url).json(&payload);
    if let Some(key) = api_key {
        if !key.trim().is_empty() {
            req = req.bearer_auth(key.trim());
        }
    }
    let resp = req
        .send()
        .await
        .map_err(|e| AppError::Llm(format!("请求 OpenAI 兼容接口失败: {e}")))?;
    let status = resp.status();
    let body: Value = resp
        .json()
        .await
        .map_err(|e| AppError::Llm(format!("解析 OpenAI 响应 JSON 失败: {e}")))?;
    if !status.is_success() {
        return Err(AppError::Llm(format!("HTTP {status}: {body}")));
    }
    parse_openai_response(&body)
}

// ====================== Anthropic Messages API ======================

pub fn build_anthropic_url(base_url: &str) -> String {
    let clean = base_url.trim().trim_end_matches('/');
    if clean.ends_with("/v1/messages") {
        clean.to_string()
    } else if clean.ends_with("/v1") {
        format!("{clean}/messages")
    } else {
        format!("{clean}/v1/messages")
    }
}

pub fn build_anthropic_payload(
    config: &LlmProviderConfig,
    system_prompt: &str,
    messages: &[LlmMessage],
    tools: &[LlmToolSpec],
) -> Value {
    let mut api_messages = Vec::new();
    for msg in messages {
        match msg.role.as_str() {
            "user" => {
                if let Some(png_b64) = &msg.image_png_base64 {
                    api_messages.push(json!({
                        "role": "user",
                        "content": [
                            {
                                "type": "image",
                                "source": {
                                    "type": "base64",
                                    "media_type": "image/png",
                                    "data": png_b64
                                }
                            },
                            { "type": "text", "text": msg.content }
                        ]
                    }));
                } else {
                    api_messages.push(json!({ "role": "user", "content": msg.content }));
                }
            }
            "assistant" => {
                let mut blocks = Vec::new();
                if !msg.content.is_empty() {
                    blocks.push(json!({ "type": "text", "text": msg.content }));
                }
                for c in &msg.tool_calls {
                    blocks.push(json!({
                        "type": "tool_use",
                        "id": c.id,
                        "name": c.name,
                        "input": c.arguments,
                    }));
                }
                api_messages.push(json!({ "role": "assistant", "content": blocks }));
            }
            "tool" => {
                api_messages.push(json!({
                    "role": "user",
                    "content": [{
                        "type": "tool_result",
                        "tool_use_id": msg.tool_call_id.clone().unwrap_or_default(),
                        "content": msg.content,
                    }]
                }));
            }
            _ => {}
        }
    }

    let mut payload = json!({
        "model": config.model,
        "system": system_prompt,
        "messages": api_messages,
        "max_tokens": config.max_tokens,
        "temperature": config.temperature,
    });

    if !tools.is_empty() {
        let tool_defs: Vec<Value> = tools
            .iter()
            .map(|t| {
                json!({
                    "name": t.name,
                    "description": t.description,
                    "input_schema": t.parameters,
                })
            })
            .collect();
        payload["tools"] = Value::Array(tool_defs);
    }

    payload
}

pub fn parse_anthropic_response(body: &Value) -> AppResult<LlmTurnResponse> {
    let blocks = body
        .get("content")
        .and_then(|v| v.as_array())
        .ok_or_else(|| AppError::Llm(format!("Anthropic 响应缺少 content 数组: {body}")))?;

    let mut text_parts = Vec::new();
    let mut tool_calls = Vec::new();
    for block in blocks {
        match block.get("type").and_then(|v| v.as_str()) {
            Some("text") => {
                if let Some(t) = block.get("text").and_then(|v| v.as_str()) {
                    text_parts.push(t);
                }
            }
            Some("tool_use") => {
                let id = block
                    .get("id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("tool_call")
                    .to_string();
                let name = block
                    .get("name")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| AppError::Llm("Anthropic tool_use 缺少 name".to_string()))?
                    .to_string();
                let arguments = block.get("input").cloned().unwrap_or_else(|| json!({}));
                tool_calls.push(LlmToolCall {
                    id,
                    name,
                    arguments,
                });
            }
            _ => {}
        }
    }

    Ok(LlmTurnResponse {
        text: text_parts.join("\n"),
        tool_calls,
    })
}

async fn call_anthropic(
    client: &Client,
    config: &LlmProviderConfig,
    api_key: Option<&str>,
    system_prompt: &str,
    messages: &[LlmMessage],
    tools: &[LlmToolSpec],
) -> AppResult<LlmTurnResponse> {
    let url = build_anthropic_url(&config.base_url);
    let payload = build_anthropic_payload(config, system_prompt, messages, tools);
    let mut req = client
        .post(url)
        .header("anthropic-version", "2023-06-01")
        .json(&payload);
    if let Some(key) = api_key {
        if !key.trim().is_empty() {
            req = req.header("x-api-key", key.trim());
        }
    }
    let resp = req
        .send()
        .await
        .map_err(|e| AppError::Llm(format!("请求 Anthropic 接口失败: {e}")))?;
    let status = resp.status();
    let body: Value = resp
        .json()
        .await
        .map_err(|e| AppError::Llm(format!("解析 Anthropic 响应 JSON 失败: {e}")))?;
    if !status.is_success() {
        return Err(AppError::Llm(format!("HTTP {status}: {body}")));
    }
    parse_anthropic_response(&body)
}

// ====================== Google Gemini API ======================

pub fn build_gemini_url(base_url: &str, model: &str) -> String {
    let clean = base_url.trim().trim_end_matches('/');
    format!("{clean}/models/{model}:generateContent")
}

pub fn build_gemini_payload(
    config: &LlmProviderConfig,
    system_prompt: &str,
    messages: &[LlmMessage],
    tools: &[LlmToolSpec],
) -> Value {
    let mut contents = Vec::new();
    for msg in messages {
        match msg.role.as_str() {
            "user" => {
                let mut parts = vec![json!({ "text": msg.content })];
                if let Some(png_b64) = &msg.image_png_base64 {
                    parts.push(json!({
                        "inlineData": {
                            "mimeType": "image/png",
                            "data": png_b64
                        }
                    }));
                }
                contents.push(json!({ "role": "user", "parts": parts }));
            }
            "assistant" => {
                let mut parts = Vec::new();
                if !msg.content.is_empty() {
                    parts.push(json!({ "text": msg.content }));
                }
                for c in &msg.tool_calls {
                    parts.push(json!({
                        "functionCall": {
                            "name": c.name,
                            "args": c.arguments,
                        }
                    }));
                }
                contents.push(json!({ "role": "model", "parts": parts }));
            }
            "tool" => {
                contents.push(json!({
                    "role": "user",
                    "parts": [{
                        "functionResponse": {
                            "name": msg.tool_name.clone().unwrap_or_else(|| "tool".to_string()),
                            "response": { "result": msg.content }
                        }
                    }]
                }));
            }
            _ => {}
        }
    }

    let mut payload = json!({
        "systemInstruction": { "parts": [{ "text": system_prompt }] },
        "contents": contents,
        "generationConfig": {
            "temperature": config.temperature,
            "maxOutputTokens": config.max_tokens,
        }
    });

    if !tools.is_empty() {
        let decls: Vec<Value> = tools
            .iter()
            .map(|t| {
                json!({
                    "name": t.name,
                    "description": t.description,
                    "parameters": t.parameters,
                })
            })
            .collect();
        payload["tools"] = json!([{ "functionDeclarations": decls }]);
    }

    payload
}

pub fn parse_gemini_response(body: &Value) -> AppResult<LlmTurnResponse> {
    let parts = body
        .pointer("/candidates/0/content/parts")
        .and_then(|v| v.as_array())
        .ok_or_else(|| {
            AppError::Llm(format!(
                "Gemini 响应缺少 candidates[0].content.parts: {body}"
            ))
        })?;

    let mut text_parts = Vec::new();
    let mut tool_calls = Vec::new();
    for (idx, part) in parts.iter().enumerate() {
        if let Some(t) = part.get("text").and_then(|v| v.as_str()) {
            text_parts.push(t);
        }
        if let Some(fc) = part.get("functionCall") {
            let name = fc
                .get("name")
                .and_then(|v| v.as_str())
                .ok_or_else(|| AppError::Llm("Gemini functionCall 缺少 name".to_string()))?
                .to_string();
            let arguments = fc.get("args").cloned().unwrap_or_else(|| json!({}));
            tool_calls.push(LlmToolCall {
                id: format!("gemini_call_{idx}"),
                name,
                arguments,
            });
        }
    }

    Ok(LlmTurnResponse {
        text: text_parts.join("\n"),
        tool_calls,
    })
}

async fn call_gemini(
    client: &Client,
    config: &LlmProviderConfig,
    api_key: Option<&str>,
    system_prompt: &str,
    messages: &[LlmMessage],
    tools: &[LlmToolSpec],
) -> AppResult<LlmTurnResponse> {
    let url = build_gemini_url(&config.base_url, &config.model);
    let payload = build_gemini_payload(config, system_prompt, messages, tools);
    let mut req = client.post(url).json(&payload);
    if let Some(key) = api_key {
        if !key.trim().is_empty() {
            req = req.query(&[("key", key.trim())]);
        }
    }
    let resp = req
        .send()
        .await
        .map_err(|e| AppError::Llm(format!("请求 Gemini 接口失败: {e}")))?;
    let status = resp.status();
    let body: Value = resp
        .json()
        .await
        .map_err(|e| AppError::Llm(format!("解析 Gemini 响应 JSON 失败: {e}")))?;
    if !status.is_success() {
        return Err(AppError::Llm(format!("HTTP {status}: {body}")));
    }
    parse_gemini_response(&body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_config(protocol: LlmProtocol, base_url: &str, model: &str) -> LlmProviderConfig {
        LlmProviderConfig {
            id: "p1".to_string(),
            name: "测试配置".to_string(),
            protocol,
            base_url: base_url.to_string(),
            model: model.to_string(),
            temperature: 0.2,
            max_tokens: 2048,
            supports_vision: true,
            is_default: true,
            has_api_key: true,
            created_at: String::new(),
            updated_at: String::new(),
        }
    }

    #[test]
    fn url_builders_handle_trailing_slashes_and_suffixes() {
        assert_eq!(
            build_openai_url("https://api.openai.com/v1/"),
            "https://api.openai.com/v1/chat/completions"
        );
        assert_eq!(
            build_openai_url("https://api.openai.com/v1/chat/completions"),
            "https://api.openai.com/v1/chat/completions"
        );
        assert_eq!(
            build_anthropic_url("https://api.anthropic.com"),
            "https://api.anthropic.com/v1/messages"
        );
        assert_eq!(
            build_anthropic_url("https://api.anthropic.com/v1/"),
            "https://api.anthropic.com/v1/messages"
        );
        assert_eq!(
            build_gemini_url("https://generativelanguage.googleapis.com/v1beta", "gemini-2.5-pro"),
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-pro:generateContent"
        );
    }

    #[test]
    fn parse_openai_tool_call_response() {
        let body = json!({
            "choices": [{
                "message": {
                    "content": "正在生成甜甜圈模型",
                    "tool_calls": [{
                        "id": "call_1",
                        "type": "function",
                        "function": {
                            "name": "eval_sculta",
                            "arguments": "{\"code\":\"d = torus(20, 6)\",\"summary\":\"甜甜圈\"}"
                        }
                    }]
                }
            }]
        });
        let parsed = parse_openai_response(&body).expect("解析应成功");
        assert_eq!(parsed.text, "正在生成甜甜圈模型");
        assert_eq!(parsed.tool_calls.len(), 1);
        assert_eq!(parsed.tool_calls[0].name, "eval_sculta");
        assert_eq!(parsed.tool_calls[0].arguments["code"], "d = torus(20, 6)");
    }

    #[test]
    fn parse_anthropic_tool_use_response() {
        let body = json!({
            "content": [
                { "type": "text", "text": "开始校验模型" },
                { "type": "tool_use", "id": "tu_1", "name": "inspect_model", "input": {} }
            ]
        });
        let parsed = parse_anthropic_response(&body).expect("解析应成功");
        assert_eq!(parsed.text, "开始校验模型");
        assert_eq!(parsed.tool_calls.len(), 1);
        assert_eq!(parsed.tool_calls[0].name, "inspect_model");
    }

    #[test]
    fn parse_gemini_function_call_response() {
        let body = json!({
            "candidates": [{
                "content": {
                    "parts": [
                        { "text": "生成齿轮" },
                        { "functionCall": { "name": "eval_sculta", "args": { "code": "g = gear(12)" } } }
                    ]
                }
            }]
        });
        let parsed = parse_gemini_response(&body).expect("解析应成功");
        assert_eq!(parsed.text, "生成齿轮");
        assert_eq!(parsed.tool_calls.len(), 1);
        assert_eq!(parsed.tool_calls[0].arguments["code"], "g = gear(12)");
    }

    #[test]
    fn openai_payload_encodes_vision_image_as_data_url() {
        let cfg = sample_config(
            LlmProtocol::OpenaiCompatible,
            "https://api.openai.com/v1",
            "gpt-4o",
        );
        let msgs = vec![LlmMessage::user_with_image(
            "检查模型外观",
            "QUJD".to_string(),
        )];
        let payload = build_openai_payload(&cfg, "sys", &msgs, &[]);
        let url = payload["messages"][1]["content"][1]["image_url"]["url"]
            .as_str()
            .unwrap();
        assert_eq!(url, "data:image/png;base64,QUJD");
    }
}
