mod access_token;
mod common;
mod message;
#[macro_use]
mod macros;
mod model;
mod stream;

pub use crate::function::ToolCall;
pub use common::*;
pub use message::*;
pub use model::*;
pub use stream::*;

register_client!(
    (openai, "openai", OpenAIConfig, OpenAIClient),
    (
        openai_compatible,
        "openai-compatible",
        OpenAICompatibleConfig,
        OpenAICompatibleClient
    ),
    (gemini, "gemini", GeminiConfig, GeminiClient),
    (claude, "claude", ClaudeConfig, ClaudeClient),
    (cohere, "cohere", CohereConfig, CohereClient),
    (
        azure_openai,
        "azure-openai",
        AzureOpenAIConfig,
        AzureOpenAIClient
    ),
    (vertexai, "vertexai", VertexAIConfig, VertexAIClient),
    (bedrock, "bedrock", BedrockConfig, BedrockClient),
);

pub const OPENAI_COMPATIBLE_PROVIDERS: [(&str, &str); 19] = [
    ("ai21", "https://api.ai21.com/studio/v1"),
    (
        "cloudflare",
        "https://api.cloudflare.com/client/v4/accounts/{ACCOUNT_ID}/ai/v1",
    ),
    ("deepinfra", "https://api.deepinfra.com/v1/openai"),
    ("deepseek", "https://api.deepseek.com"),
    ("ernie", "https://qianfan.baidubce.com/v2"),
    ("github", "https://models.inference.ai.azure.com"),
    ("groq", "https://api.groq.com/openai/v1"),
    ("hunyuan", "https://api.hunyuan.cloud.tencent.com/v1"),
    ("minimax", "https://api.minimax.chat/v1"),
    ("mistral", "https://api.mistral.ai/v1"),
    ("moonshot", "https://api.moonshot.cn/v1"),
    ("openrouter", "https://openrouter.ai/api/v1"),
    ("perplexity", "https://api.perplexity.ai"),
    (
        "qianwen",
        "https://dashscope.aliyuncs.com/compatible-mode/v1",
    ),
    ("vuto", "https://vuto.ai/v2"),
    ("xai", "https://api.x.ai/v1"),
    ("zhipuai", "https://open.bigmodel.cn/api/paas/v4"),
    // RAG-dedicated
    ("jina", "https://api.jina.ai/v1"),
    ("voyageai", "https://api.voyageai.com/v1"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vuto_is_openai_compatible_provider() {
        let api_base = OPENAI_COMPATIBLE_PROVIDERS
            .into_iter()
            .find(|(name, _)| *name == "vuto")
            .map(|(_, api_base)| api_base);
        assert_eq!(api_base, Some("https://vuto.ai/v2"));
        assert!(list_client_types().contains(&"vuto"));
    }

    #[test]
    fn test_vuto_models_metadata() {
        let provider = ALL_PROVIDER_MODELS
            .iter()
            .find(|v| v.provider == "vuto")
            .expect("vuto provider missing from models.yaml");
        let model = provider
            .models
            .iter()
            .find(|v| v.name == "vuto-2")
            .expect("vuto-2 model missing from models.yaml");
        assert_eq!(model.max_input_tokens, Some(524288));
        assert_eq!(model.max_output_tokens, Some(16384));
        assert_eq!(model.input_price, Some(1.0));
        assert_eq!(model.output_price, Some(4.0));
        assert!(model.supports_vision);
        assert!(model.supports_function_calling);
    }
}
