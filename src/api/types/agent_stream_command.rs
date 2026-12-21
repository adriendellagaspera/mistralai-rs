pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AgentStreamCommand {
    /// The ID of the agent to use for this completion.
    #[serde(default)]
    pub agent_id: String,
    /// The `frequency_penalty` penalizes the repetition of words based on their frequency in the generated text. A higher frequency penalty discourages the model from repeating words that have already appeared frequently in the output, promoting diversity and reducing repetition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency_penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guardrails: Option<Vec<GuardrailConfig>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logprobs: Option<bool>,
    /// The maximum number of tokens to generate in the completion. The token count of your prompt plus `max_tokens` cannot exceed the model's context length.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<i64>,
    /// The prompt(s) to generate completions for, encoded as a list of dict with role and content.
    #[serde(default)]
    pub messages: Vec<CompleteAgentsStreamRequestMessagesItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_tokens: Option<i64>,
    /// Number of completions to return for each request, input tokens are only billed once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parallel_tool_calls: Option<bool>,
    /// Deprecated: the API accepts this field but ignores it, and it will be removed in a future major version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prediction: Option<Prediction>,
    /// The `presence_penalty` determines how much the model penalizes the repetition of words or phrases. A higher presence penalty encourages the model to use a wider variety of words and phrases, making the output more diverse and creative.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presence_penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_cache_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_logprobs: Option<bool>,
    /// Allows toggling between the reasoning mode and no system prompt. When set to `reasoning` the system prompt for reasoning models will be used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_mode: Option<MistralPromptMode>,
    /// The seed to use for random sampling. If set, different calls will generate deterministic results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub random_seed: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<ReasoningEffort>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repetition_penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_format: Option<ResponseFormat>,
    /// Use auto to request priority capacity with standard fallback. Use priority or fast to require priority capacity. No entitlement returns 403, exhausted priority limits return 429, and unavailable priority service returns 503. Priority requires an enabled model and an available allocation. Use standard_only to request standard capacity. An omitted field selects standard capacity, unless the customer is configured to default to auto.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_tier: Option<RequestedServiceTier>,
    /// Stop generation if this token is detected. Or if one of these tokens is detected when providing an array
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop: Option<CompleteAgentsStreamRequestStop>,
    /// Whether to stream back partial progress. If set, tokens will be sent as data-only server-side events as they become available, with the stream terminated by a data: [DONE] message. Otherwise, the server will hold the request open until the timeout or until completion, with the response containing the full result as JSON.
    pub stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<CompleteAgentsStreamRequestToolChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<CompleteAgentsStreamRequestToolsItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_k: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_logprobs: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_prompt_logprobs: Option<i64>,
}

impl AgentStreamCommand {
    pub fn builder() -> AgentStreamCommandBuilder {
        <AgentStreamCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentStreamCommandBuilder {
    agent_id: Option<String>,
    frequency_penalty: Option<f64>,
    guardrails: Option<Vec<GuardrailConfig>>,
    logprobs: Option<bool>,
    max_tokens: Option<i64>,
    messages: Option<Vec<CompleteAgentsStreamRequestMessagesItem>>,
    metadata: Option<HashMap<String, serde_json::Value>>,
    min_tokens: Option<i64>,
    n: Option<i64>,
    parallel_tool_calls: Option<bool>,
    prediction: Option<Prediction>,
    presence_penalty: Option<f64>,
    prompt_cache_key: Option<String>,
    prompt_logprobs: Option<bool>,
    prompt_mode: Option<MistralPromptMode>,
    random_seed: Option<i64>,
    reasoning_effort: Option<ReasoningEffort>,
    repetition_penalty: Option<f64>,
    response_format: Option<ResponseFormat>,
    service_tier: Option<RequestedServiceTier>,
    stop: Option<CompleteAgentsStreamRequestStop>,
    stream: Option<bool>,
    tool_choice: Option<CompleteAgentsStreamRequestToolChoice>,
    tools: Option<Vec<CompleteAgentsStreamRequestToolsItem>>,
    top_k: Option<i64>,
    top_logprobs: Option<i64>,
    top_prompt_logprobs: Option<i64>,
}

impl AgentStreamCommandBuilder {
    pub fn agent_id(mut self, value: impl Into<String>) -> Self {
        self.agent_id = Some(value.into());
        self
    }

    pub fn frequency_penalty(mut self, value: f64) -> Self {
        self.frequency_penalty = Some(value);
        self
    }

    pub fn guardrails(mut self, value: Vec<GuardrailConfig>) -> Self {
        self.guardrails = Some(value);
        self
    }

    pub fn logprobs(mut self, value: bool) -> Self {
        self.logprobs = Some(value);
        self
    }

    pub fn max_tokens(mut self, value: i64) -> Self {
        self.max_tokens = Some(value);
        self
    }

    pub fn messages(mut self, value: Vec<CompleteAgentsStreamRequestMessagesItem>) -> Self {
        self.messages = Some(value);
        self
    }

    pub fn metadata(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn min_tokens(mut self, value: i64) -> Self {
        self.min_tokens = Some(value);
        self
    }

    pub fn n(mut self, value: i64) -> Self {
        self.n = Some(value);
        self
    }

    pub fn parallel_tool_calls(mut self, value: bool) -> Self {
        self.parallel_tool_calls = Some(value);
        self
    }

    pub fn prediction(mut self, value: Prediction) -> Self {
        self.prediction = Some(value);
        self
    }

    pub fn presence_penalty(mut self, value: f64) -> Self {
        self.presence_penalty = Some(value);
        self
    }

    pub fn prompt_cache_key(mut self, value: impl Into<String>) -> Self {
        self.prompt_cache_key = Some(value.into());
        self
    }

    pub fn prompt_logprobs(mut self, value: bool) -> Self {
        self.prompt_logprobs = Some(value);
        self
    }

    pub fn prompt_mode(mut self, value: MistralPromptMode) -> Self {
        self.prompt_mode = Some(value);
        self
    }

    pub fn random_seed(mut self, value: i64) -> Self {
        self.random_seed = Some(value);
        self
    }

    pub fn reasoning_effort(mut self, value: ReasoningEffort) -> Self {
        self.reasoning_effort = Some(value);
        self
    }

    pub fn repetition_penalty(mut self, value: f64) -> Self {
        self.repetition_penalty = Some(value);
        self
    }

    pub fn response_format(mut self, value: ResponseFormat) -> Self {
        self.response_format = Some(value);
        self
    }

    pub fn service_tier(mut self, value: RequestedServiceTier) -> Self {
        self.service_tier = Some(value);
        self
    }

    pub fn stop(mut self, value: CompleteAgentsStreamRequestStop) -> Self {
        self.stop = Some(value);
        self
    }

    pub fn stream(mut self, value: bool) -> Self {
        self.stream = Some(value);
        self
    }

    pub fn tool_choice(mut self, value: CompleteAgentsStreamRequestToolChoice) -> Self {
        self.tool_choice = Some(value);
        self
    }

    pub fn tools(mut self, value: Vec<CompleteAgentsStreamRequestToolsItem>) -> Self {
        self.tools = Some(value);
        self
    }

    pub fn top_k(mut self, value: i64) -> Self {
        self.top_k = Some(value);
        self
    }

    pub fn top_logprobs(mut self, value: i64) -> Self {
        self.top_logprobs = Some(value);
        self
    }

    pub fn top_prompt_logprobs(mut self, value: i64) -> Self {
        self.top_prompt_logprobs = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentStreamCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`agent_id`](AgentStreamCommandBuilder::agent_id)
    /// - [`messages`](AgentStreamCommandBuilder::messages)
    /// - [`stream`](AgentStreamCommandBuilder::stream)
    pub fn build(self) -> Result<AgentStreamCommand, BuildError> {
        Ok(AgentStreamCommand {
            agent_id: self
                .agent_id
                .ok_or_else(|| BuildError::missing_field("agent_id"))?,
            frequency_penalty: self.frequency_penalty,
            guardrails: self.guardrails,
            logprobs: self.logprobs,
            max_tokens: self.max_tokens,
            messages: self
                .messages
                .ok_or_else(|| BuildError::missing_field("messages"))?,
            metadata: self.metadata,
            min_tokens: self.min_tokens,
            n: self.n,
            parallel_tool_calls: self.parallel_tool_calls,
            prediction: self.prediction,
            presence_penalty: self.presence_penalty,
            prompt_cache_key: self.prompt_cache_key,
            prompt_logprobs: self.prompt_logprobs,
            prompt_mode: self.prompt_mode,
            random_seed: self.random_seed,
            reasoning_effort: self.reasoning_effort,
            repetition_penalty: self.repetition_penalty,
            response_format: self.response_format,
            service_tier: self.service_tier,
            stop: self.stop,
            stream: self
                .stream
                .ok_or_else(|| BuildError::missing_field("stream"))?,
            tool_choice: self.tool_choice,
            tools: self.tools,
            top_k: self.top_k,
            top_logprobs: self.top_logprobs,
            top_prompt_logprobs: self.top_prompt_logprobs,
        })
    }
}
