use super::openai::*;
use super::*;

use anyhow::Result;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct AzureOpenAIConfig {
    pub name: Option<String>,
    pub api_base: Option<String>,
    pub api_key: Option<String>,
    #[serde(default)]
    pub models: Vec<ModelData>,
    pub patch: Option<RequestPatch>,
    pub extra: Option<ExtraConfig>,
}

impl AzureOpenAIClient {
    config_get_fn!(api_base, get_api_base);
    config_get_fn!(api_key, get_api_key);

    pub const PROMPTS: [PromptAction<'static>; 2] = [
        (
            "api_base",
            "API Base",
            Some("e.g. https://{RESOURCE}.openai.azure.com"),
        ),
        ("api_key", "API Key", None),
    ];
}

impl_client_trait!(
    AzureOpenAIClient,
    (
        prepare_chat_completions,
        openai_chat_completions,
        openai_chat_completions_streaming
    ),
    (prepare_embeddings, openai_embeddings),
    (noop_prepare_rerank, noop_rerank),
);

fn prepare_chat_completions(
    self_: &AzureOpenAIClient,
    data: ChatCompletionsData,
) -> Result<RequestData> {
    let api_base = self_.get_api_base()?;
    let api_key = self_.get_api_key()?;

    let url = format!(
        "{}/openai/deployments/{}/chat/completions?api-version=2024-12-01-preview",
        api_base.trim_end_matches('/'),
        self_.model.real_name()
    );

    let body = openai_build_chat_completions_body(data, &self_.model);

    let mut request_data = RequestData::new(url, body);

    request_data.header("api-key", api_key);

    Ok(request_data)
}

fn prepare_embeddings(self_: &AzureOpenAIClient, data: &EmbeddingsData) -> Result<RequestData> {
    let api_base = self_.get_api_base()?;
    let api_key = self_.get_api_key()?;

    let url = format!(
        "{}/openai/deployments/{}/embeddings?api-version=2024-10-21",
        api_base.trim_end_matches('/'),
        self_.model.real_name()
    );

    let body = openai_build_embeddings_body(data, &self_.model);

    let mut request_data = RequestData::new(url, body);

    request_data.header("api-key", api_key);

    Ok(request_data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use parking_lot::RwLock;
    use std::sync::Arc;

    fn make_client(api_base: &str, model: &str) -> AzureOpenAIClient {
        AzureOpenAIClient {
            global_config: Arc::new(RwLock::new(Config::default())),
            config: AzureOpenAIConfig {
                name: None,
                api_base: Some(api_base.into()),
                api_key: Some("test-key".into()),
                models: vec![],
                patch: None,
                extra: None,
            },
            model: Model::new("azure-openai", model),
        }
    }

    #[test]
    fn test_azure_openai_trims_trailing_slash_in_api_base() {
        let chat_client = make_client("https://my-resource.openai.azure.com/", "gpt-4o");
        let chat_data = ChatCompletionsData {
            messages: vec![],
            temperature: None,
            top_p: None,
            functions: None,
            stream: false,
        };
        let chat_req = prepare_chat_completions(&chat_client, chat_data).unwrap();
        assert_eq!(
            chat_req.url,
            "https://my-resource.openai.azure.com/openai/deployments/gpt-4o/chat/completions?api-version=2024-12-01-preview"
        );

        let emb_client = make_client(
            "https://my-resource.openai.azure.com///",
            "text-embedding-3-small",
        );
        let emb_data = EmbeddingsData::new(vec!["hello".into()], false);
        let emb_req = prepare_embeddings(&emb_client, &emb_data).unwrap();
        assert_eq!(
            emb_req.url,
            "https://my-resource.openai.azure.com/openai/deployments/text-embedding-3-small/embeddings?api-version=2024-10-21"
        );
    }
}
