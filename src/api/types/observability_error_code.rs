pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ObservabilityErrorCode {
    UnknownError,
    ValidationError,
    AuthForbidden,
    AuthForbiddenNotWorkspaceAdmin,
    AuthForbiddenWorkspaceNotFound,
    AuthForbiddenRoleNotFound,
    AuthUnauthorized,
    FeatureNotSupported,
    FieldsBadRequest,
    SearchBadRequest,
    DatabaseError,
    DatabaseTimeout,
    DatabaseUnavailable,
    DatabaseQueryError,
    SearchFilterToSqlConversionError,
    JudgeConversationFormatError,
    JudgeMistralApiError,
    JudgeMistralApiTimeout,
    JudgeNameAlreadyExists,
    JudgeNotFound,
    JudgeDidNotChange,
    JudgeWritesFrozen,
    DatasetNotFound,
    DatasetTaskNotFound,
    DatasetRecordNotFound,
    DatasetRecordIdConflict,
    DatasetRecordFormatError,
    AgentNotFound,
    AgentMistralApiError,
    EvaluationNotFound,
    EvaluationCurrentlyRunning,
    EvaluationRecordNotFound,
    EvaluationRunNotFound,
    EvaluationRunTransitionIsInvalid,
    EvaluationRunTransitionIsRunningAlready,
    EvaluationRunTransitionError,
    EvaluationRunOutputRecordConflict,
    EvaluationRunInputRecordConflict,
    TemplateError,
    TemplateSyntaxError,
    ProjectNotFound,
    ProjectNameAlreadyExists,
    PipelineConfigNotFound,
    PipelineConfigAlreadyExists,
    DestinationNotFound,
    DestinationAlreadyExists,
    WorkspaceNotFound,
    PipelineNotFound,
    PipelineAlreadyExists,
    ScorerNotFound,
    ScorerAlreadyExists,
    ScorerInUse,
    ScorerConfigKindMismatch,
    ScorerTemplateNotFound,
    EvaluationNameAlreadyExists,
    EvaluationRunNotInEvaluation,
    ComparisonWorkLimitExceeded,
    ComparisonRunsChanged,
    OptimizationNotFound,
    OptimizationTrialKeyAlreadyExists,
    OptimizationTrialObservationAlreadyExists,
    TracesFilterQueryParseError,
    TraceNotFound,
    SpanNotFound,
    OcsfNotEnabled,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ObservabilityErrorCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::UnknownError => serializer.serialize_str("UNKNOWN_ERROR"),
            Self::ValidationError => serializer.serialize_str("VALIDATION_ERROR"),
            Self::AuthForbidden => serializer.serialize_str("AUTH_FORBIDDEN"),
            Self::AuthForbiddenNotWorkspaceAdmin => {
                serializer.serialize_str("AUTH_FORBIDDEN_NOT_WORKSPACE_ADMIN")
            }
            Self::AuthForbiddenWorkspaceNotFound => {
                serializer.serialize_str("AUTH_FORBIDDEN_WORKSPACE_NOT_FOUND")
            }
            Self::AuthForbiddenRoleNotFound => {
                serializer.serialize_str("AUTH_FORBIDDEN_ROLE_NOT_FOUND")
            }
            Self::AuthUnauthorized => serializer.serialize_str("AUTH_UNAUTHORIZED"),
            Self::FeatureNotSupported => serializer.serialize_str("FEATURE_NOT_SUPPORTED"),
            Self::FieldsBadRequest => serializer.serialize_str("FIELDS_BAD_REQUEST"),
            Self::SearchBadRequest => serializer.serialize_str("SEARCH_BAD_REQUEST"),
            Self::DatabaseError => serializer.serialize_str("DATABASE_ERROR"),
            Self::DatabaseTimeout => serializer.serialize_str("DATABASE_TIMEOUT"),
            Self::DatabaseUnavailable => serializer.serialize_str("DATABASE_UNAVAILABLE"),
            Self::DatabaseQueryError => serializer.serialize_str("DATABASE_QUERY_ERROR"),
            Self::SearchFilterToSqlConversionError => {
                serializer.serialize_str("SEARCH_FILTER_TO_SQL_CONVERSION_ERROR")
            }
            Self::JudgeConversationFormatError => {
                serializer.serialize_str("JUDGE_CONVERSATION_FORMAT_ERROR")
            }
            Self::JudgeMistralApiError => serializer.serialize_str("JUDGE_MISTRAL_API_ERROR"),
            Self::JudgeMistralApiTimeout => serializer.serialize_str("JUDGE_MISTRAL_API_TIMEOUT"),
            Self::JudgeNameAlreadyExists => serializer.serialize_str("JUDGE_NAME_ALREADY_EXISTS"),
            Self::JudgeNotFound => serializer.serialize_str("JUDGE_NOT_FOUND"),
            Self::JudgeDidNotChange => serializer.serialize_str("JUDGE_DID_NOT_CHANGE"),
            Self::JudgeWritesFrozen => serializer.serialize_str("JUDGE_WRITES_FROZEN"),
            Self::DatasetNotFound => serializer.serialize_str("DATASET_NOT_FOUND"),
            Self::DatasetTaskNotFound => serializer.serialize_str("DATASET_TASK_NOT_FOUND"),
            Self::DatasetRecordNotFound => serializer.serialize_str("DATASET_RECORD_NOT_FOUND"),
            Self::DatasetRecordIdConflict => serializer.serialize_str("DATASET_RECORD_ID_CONFLICT"),
            Self::DatasetRecordFormatError => {
                serializer.serialize_str("DATASET_RECORD_FORMAT_ERROR")
            }
            Self::AgentNotFound => serializer.serialize_str("AGENT_NOT_FOUND"),
            Self::AgentMistralApiError => serializer.serialize_str("AGENT_MISTRAL_API_ERROR"),
            Self::EvaluationNotFound => serializer.serialize_str("EVALUATION_NOT_FOUND"),
            Self::EvaluationCurrentlyRunning => {
                serializer.serialize_str("EVALUATION_CURRENTLY_RUNNING")
            }
            Self::EvaluationRecordNotFound => {
                serializer.serialize_str("EVALUATION_RECORD_NOT_FOUND")
            }
            Self::EvaluationRunNotFound => serializer.serialize_str("EVALUATION_RUN_NOT_FOUND"),
            Self::EvaluationRunTransitionIsInvalid => {
                serializer.serialize_str("EVALUATION_RUN_TRANSITION_IS_INVALID")
            }
            Self::EvaluationRunTransitionIsRunningAlready => {
                serializer.serialize_str("EVALUATION_RUN_TRANSITION_IS_RUNNING_ALREADY")
            }
            Self::EvaluationRunTransitionError => {
                serializer.serialize_str("EVALUATION_RUN_TRANSITION_ERROR")
            }
            Self::EvaluationRunOutputRecordConflict => {
                serializer.serialize_str("EVALUATION_RUN_OUTPUT_RECORD_CONFLICT")
            }
            Self::EvaluationRunInputRecordConflict => {
                serializer.serialize_str("EVALUATION_RUN_INPUT_RECORD_CONFLICT")
            }
            Self::TemplateError => serializer.serialize_str("TEMPLATE_ERROR"),
            Self::TemplateSyntaxError => serializer.serialize_str("TEMPLATE_SYNTAX_ERROR"),
            Self::ProjectNotFound => serializer.serialize_str("PROJECT_NOT_FOUND"),
            Self::ProjectNameAlreadyExists => {
                serializer.serialize_str("PROJECT_NAME_ALREADY_EXISTS")
            }
            Self::PipelineConfigNotFound => serializer.serialize_str("PIPELINE_CONFIG_NOT_FOUND"),
            Self::PipelineConfigAlreadyExists => {
                serializer.serialize_str("PIPELINE_CONFIG_ALREADY_EXISTS")
            }
            Self::DestinationNotFound => serializer.serialize_str("DESTINATION_NOT_FOUND"),
            Self::DestinationAlreadyExists => {
                serializer.serialize_str("DESTINATION_ALREADY_EXISTS")
            }
            Self::WorkspaceNotFound => serializer.serialize_str("WORKSPACE_NOT_FOUND"),
            Self::PipelineNotFound => serializer.serialize_str("PIPELINE_NOT_FOUND"),
            Self::PipelineAlreadyExists => serializer.serialize_str("PIPELINE_ALREADY_EXISTS"),
            Self::ScorerNotFound => serializer.serialize_str("SCORER_NOT_FOUND"),
            Self::ScorerAlreadyExists => serializer.serialize_str("SCORER_ALREADY_EXISTS"),
            Self::ScorerInUse => serializer.serialize_str("SCORER_IN_USE"),
            Self::ScorerConfigKindMismatch => {
                serializer.serialize_str("SCORER_CONFIG_KIND_MISMATCH")
            }
            Self::ScorerTemplateNotFound => serializer.serialize_str("SCORER_TEMPLATE_NOT_FOUND"),
            Self::EvaluationNameAlreadyExists => {
                serializer.serialize_str("EVALUATION_NAME_ALREADY_EXISTS")
            }
            Self::EvaluationRunNotInEvaluation => {
                serializer.serialize_str("EVALUATION_RUN_NOT_IN_EVALUATION")
            }
            Self::ComparisonWorkLimitExceeded => {
                serializer.serialize_str("COMPARISON_WORK_LIMIT_EXCEEDED")
            }
            Self::ComparisonRunsChanged => serializer.serialize_str("COMPARISON_RUNS_CHANGED"),
            Self::OptimizationNotFound => serializer.serialize_str("OPTIMIZATION_NOT_FOUND"),
            Self::OptimizationTrialKeyAlreadyExists => {
                serializer.serialize_str("OPTIMIZATION_TRIAL_KEY_ALREADY_EXISTS")
            }
            Self::OptimizationTrialObservationAlreadyExists => {
                serializer.serialize_str("OPTIMIZATION_TRIAL_OBSERVATION_ALREADY_EXISTS")
            }
            Self::TracesFilterQueryParseError => {
                serializer.serialize_str("TRACES_FILTER_QUERY_PARSE_ERROR")
            }
            Self::TraceNotFound => serializer.serialize_str("TRACE_NOT_FOUND"),
            Self::SpanNotFound => serializer.serialize_str("SPAN_NOT_FOUND"),
            Self::OcsfNotEnabled => serializer.serialize_str("OCSF_NOT_ENABLED"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ObservabilityErrorCode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "UNKNOWN_ERROR" => Ok(Self::UnknownError),
            "VALIDATION_ERROR" => Ok(Self::ValidationError),
            "AUTH_FORBIDDEN" => Ok(Self::AuthForbidden),
            "AUTH_FORBIDDEN_NOT_WORKSPACE_ADMIN" => Ok(Self::AuthForbiddenNotWorkspaceAdmin),
            "AUTH_FORBIDDEN_WORKSPACE_NOT_FOUND" => Ok(Self::AuthForbiddenWorkspaceNotFound),
            "AUTH_FORBIDDEN_ROLE_NOT_FOUND" => Ok(Self::AuthForbiddenRoleNotFound),
            "AUTH_UNAUTHORIZED" => Ok(Self::AuthUnauthorized),
            "FEATURE_NOT_SUPPORTED" => Ok(Self::FeatureNotSupported),
            "FIELDS_BAD_REQUEST" => Ok(Self::FieldsBadRequest),
            "SEARCH_BAD_REQUEST" => Ok(Self::SearchBadRequest),
            "DATABASE_ERROR" => Ok(Self::DatabaseError),
            "DATABASE_TIMEOUT" => Ok(Self::DatabaseTimeout),
            "DATABASE_UNAVAILABLE" => Ok(Self::DatabaseUnavailable),
            "DATABASE_QUERY_ERROR" => Ok(Self::DatabaseQueryError),
            "SEARCH_FILTER_TO_SQL_CONVERSION_ERROR" => Ok(Self::SearchFilterToSqlConversionError),
            "JUDGE_CONVERSATION_FORMAT_ERROR" => Ok(Self::JudgeConversationFormatError),
            "JUDGE_MISTRAL_API_ERROR" => Ok(Self::JudgeMistralApiError),
            "JUDGE_MISTRAL_API_TIMEOUT" => Ok(Self::JudgeMistralApiTimeout),
            "JUDGE_NAME_ALREADY_EXISTS" => Ok(Self::JudgeNameAlreadyExists),
            "JUDGE_NOT_FOUND" => Ok(Self::JudgeNotFound),
            "JUDGE_DID_NOT_CHANGE" => Ok(Self::JudgeDidNotChange),
            "JUDGE_WRITES_FROZEN" => Ok(Self::JudgeWritesFrozen),
            "DATASET_NOT_FOUND" => Ok(Self::DatasetNotFound),
            "DATASET_TASK_NOT_FOUND" => Ok(Self::DatasetTaskNotFound),
            "DATASET_RECORD_NOT_FOUND" => Ok(Self::DatasetRecordNotFound),
            "DATASET_RECORD_ID_CONFLICT" => Ok(Self::DatasetRecordIdConflict),
            "DATASET_RECORD_FORMAT_ERROR" => Ok(Self::DatasetRecordFormatError),
            "AGENT_NOT_FOUND" => Ok(Self::AgentNotFound),
            "AGENT_MISTRAL_API_ERROR" => Ok(Self::AgentMistralApiError),
            "EVALUATION_NOT_FOUND" => Ok(Self::EvaluationNotFound),
            "EVALUATION_CURRENTLY_RUNNING" => Ok(Self::EvaluationCurrentlyRunning),
            "EVALUATION_RECORD_NOT_FOUND" => Ok(Self::EvaluationRecordNotFound),
            "EVALUATION_RUN_NOT_FOUND" => Ok(Self::EvaluationRunNotFound),
            "EVALUATION_RUN_TRANSITION_IS_INVALID" => Ok(Self::EvaluationRunTransitionIsInvalid),
            "EVALUATION_RUN_TRANSITION_IS_RUNNING_ALREADY" => {
                Ok(Self::EvaluationRunTransitionIsRunningAlready)
            }
            "EVALUATION_RUN_TRANSITION_ERROR" => Ok(Self::EvaluationRunTransitionError),
            "EVALUATION_RUN_OUTPUT_RECORD_CONFLICT" => Ok(Self::EvaluationRunOutputRecordConflict),
            "EVALUATION_RUN_INPUT_RECORD_CONFLICT" => Ok(Self::EvaluationRunInputRecordConflict),
            "TEMPLATE_ERROR" => Ok(Self::TemplateError),
            "TEMPLATE_SYNTAX_ERROR" => Ok(Self::TemplateSyntaxError),
            "PROJECT_NOT_FOUND" => Ok(Self::ProjectNotFound),
            "PROJECT_NAME_ALREADY_EXISTS" => Ok(Self::ProjectNameAlreadyExists),
            "PIPELINE_CONFIG_NOT_FOUND" => Ok(Self::PipelineConfigNotFound),
            "PIPELINE_CONFIG_ALREADY_EXISTS" => Ok(Self::PipelineConfigAlreadyExists),
            "DESTINATION_NOT_FOUND" => Ok(Self::DestinationNotFound),
            "DESTINATION_ALREADY_EXISTS" => Ok(Self::DestinationAlreadyExists),
            "WORKSPACE_NOT_FOUND" => Ok(Self::WorkspaceNotFound),
            "PIPELINE_NOT_FOUND" => Ok(Self::PipelineNotFound),
            "PIPELINE_ALREADY_EXISTS" => Ok(Self::PipelineAlreadyExists),
            "SCORER_NOT_FOUND" => Ok(Self::ScorerNotFound),
            "SCORER_ALREADY_EXISTS" => Ok(Self::ScorerAlreadyExists),
            "SCORER_IN_USE" => Ok(Self::ScorerInUse),
            "SCORER_CONFIG_KIND_MISMATCH" => Ok(Self::ScorerConfigKindMismatch),
            "SCORER_TEMPLATE_NOT_FOUND" => Ok(Self::ScorerTemplateNotFound),
            "EVALUATION_NAME_ALREADY_EXISTS" => Ok(Self::EvaluationNameAlreadyExists),
            "EVALUATION_RUN_NOT_IN_EVALUATION" => Ok(Self::EvaluationRunNotInEvaluation),
            "COMPARISON_WORK_LIMIT_EXCEEDED" => Ok(Self::ComparisonWorkLimitExceeded),
            "COMPARISON_RUNS_CHANGED" => Ok(Self::ComparisonRunsChanged),
            "OPTIMIZATION_NOT_FOUND" => Ok(Self::OptimizationNotFound),
            "OPTIMIZATION_TRIAL_KEY_ALREADY_EXISTS" => Ok(Self::OptimizationTrialKeyAlreadyExists),
            "OPTIMIZATION_TRIAL_OBSERVATION_ALREADY_EXISTS" => {
                Ok(Self::OptimizationTrialObservationAlreadyExists)
            }
            "TRACES_FILTER_QUERY_PARSE_ERROR" => Ok(Self::TracesFilterQueryParseError),
            "TRACE_NOT_FOUND" => Ok(Self::TraceNotFound),
            "SPAN_NOT_FOUND" => Ok(Self::SpanNotFound),
            "OCSF_NOT_ENABLED" => Ok(Self::OcsfNotEnabled),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ObservabilityErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownError => write!(f, "UNKNOWN_ERROR"),
            Self::ValidationError => write!(f, "VALIDATION_ERROR"),
            Self::AuthForbidden => write!(f, "AUTH_FORBIDDEN"),
            Self::AuthForbiddenNotWorkspaceAdmin => write!(f, "AUTH_FORBIDDEN_NOT_WORKSPACE_ADMIN"),
            Self::AuthForbiddenWorkspaceNotFound => write!(f, "AUTH_FORBIDDEN_WORKSPACE_NOT_FOUND"),
            Self::AuthForbiddenRoleNotFound => write!(f, "AUTH_FORBIDDEN_ROLE_NOT_FOUND"),
            Self::AuthUnauthorized => write!(f, "AUTH_UNAUTHORIZED"),
            Self::FeatureNotSupported => write!(f, "FEATURE_NOT_SUPPORTED"),
            Self::FieldsBadRequest => write!(f, "FIELDS_BAD_REQUEST"),
            Self::SearchBadRequest => write!(f, "SEARCH_BAD_REQUEST"),
            Self::DatabaseError => write!(f, "DATABASE_ERROR"),
            Self::DatabaseTimeout => write!(f, "DATABASE_TIMEOUT"),
            Self::DatabaseUnavailable => write!(f, "DATABASE_UNAVAILABLE"),
            Self::DatabaseQueryError => write!(f, "DATABASE_QUERY_ERROR"),
            Self::SearchFilterToSqlConversionError => {
                write!(f, "SEARCH_FILTER_TO_SQL_CONVERSION_ERROR")
            }
            Self::JudgeConversationFormatError => write!(f, "JUDGE_CONVERSATION_FORMAT_ERROR"),
            Self::JudgeMistralApiError => write!(f, "JUDGE_MISTRAL_API_ERROR"),
            Self::JudgeMistralApiTimeout => write!(f, "JUDGE_MISTRAL_API_TIMEOUT"),
            Self::JudgeNameAlreadyExists => write!(f, "JUDGE_NAME_ALREADY_EXISTS"),
            Self::JudgeNotFound => write!(f, "JUDGE_NOT_FOUND"),
            Self::JudgeDidNotChange => write!(f, "JUDGE_DID_NOT_CHANGE"),
            Self::JudgeWritesFrozen => write!(f, "JUDGE_WRITES_FROZEN"),
            Self::DatasetNotFound => write!(f, "DATASET_NOT_FOUND"),
            Self::DatasetTaskNotFound => write!(f, "DATASET_TASK_NOT_FOUND"),
            Self::DatasetRecordNotFound => write!(f, "DATASET_RECORD_NOT_FOUND"),
            Self::DatasetRecordIdConflict => write!(f, "DATASET_RECORD_ID_CONFLICT"),
            Self::DatasetRecordFormatError => write!(f, "DATASET_RECORD_FORMAT_ERROR"),
            Self::AgentNotFound => write!(f, "AGENT_NOT_FOUND"),
            Self::AgentMistralApiError => write!(f, "AGENT_MISTRAL_API_ERROR"),
            Self::EvaluationNotFound => write!(f, "EVALUATION_NOT_FOUND"),
            Self::EvaluationCurrentlyRunning => write!(f, "EVALUATION_CURRENTLY_RUNNING"),
            Self::EvaluationRecordNotFound => write!(f, "EVALUATION_RECORD_NOT_FOUND"),
            Self::EvaluationRunNotFound => write!(f, "EVALUATION_RUN_NOT_FOUND"),
            Self::EvaluationRunTransitionIsInvalid => {
                write!(f, "EVALUATION_RUN_TRANSITION_IS_INVALID")
            }
            Self::EvaluationRunTransitionIsRunningAlready => {
                write!(f, "EVALUATION_RUN_TRANSITION_IS_RUNNING_ALREADY")
            }
            Self::EvaluationRunTransitionError => write!(f, "EVALUATION_RUN_TRANSITION_ERROR"),
            Self::EvaluationRunOutputRecordConflict => {
                write!(f, "EVALUATION_RUN_OUTPUT_RECORD_CONFLICT")
            }
            Self::EvaluationRunInputRecordConflict => {
                write!(f, "EVALUATION_RUN_INPUT_RECORD_CONFLICT")
            }
            Self::TemplateError => write!(f, "TEMPLATE_ERROR"),
            Self::TemplateSyntaxError => write!(f, "TEMPLATE_SYNTAX_ERROR"),
            Self::ProjectNotFound => write!(f, "PROJECT_NOT_FOUND"),
            Self::ProjectNameAlreadyExists => write!(f, "PROJECT_NAME_ALREADY_EXISTS"),
            Self::PipelineConfigNotFound => write!(f, "PIPELINE_CONFIG_NOT_FOUND"),
            Self::PipelineConfigAlreadyExists => write!(f, "PIPELINE_CONFIG_ALREADY_EXISTS"),
            Self::DestinationNotFound => write!(f, "DESTINATION_NOT_FOUND"),
            Self::DestinationAlreadyExists => write!(f, "DESTINATION_ALREADY_EXISTS"),
            Self::WorkspaceNotFound => write!(f, "WORKSPACE_NOT_FOUND"),
            Self::PipelineNotFound => write!(f, "PIPELINE_NOT_FOUND"),
            Self::PipelineAlreadyExists => write!(f, "PIPELINE_ALREADY_EXISTS"),
            Self::ScorerNotFound => write!(f, "SCORER_NOT_FOUND"),
            Self::ScorerAlreadyExists => write!(f, "SCORER_ALREADY_EXISTS"),
            Self::ScorerInUse => write!(f, "SCORER_IN_USE"),
            Self::ScorerConfigKindMismatch => write!(f, "SCORER_CONFIG_KIND_MISMATCH"),
            Self::ScorerTemplateNotFound => write!(f, "SCORER_TEMPLATE_NOT_FOUND"),
            Self::EvaluationNameAlreadyExists => write!(f, "EVALUATION_NAME_ALREADY_EXISTS"),
            Self::EvaluationRunNotInEvaluation => write!(f, "EVALUATION_RUN_NOT_IN_EVALUATION"),
            Self::ComparisonWorkLimitExceeded => write!(f, "COMPARISON_WORK_LIMIT_EXCEEDED"),
            Self::ComparisonRunsChanged => write!(f, "COMPARISON_RUNS_CHANGED"),
            Self::OptimizationNotFound => write!(f, "OPTIMIZATION_NOT_FOUND"),
            Self::OptimizationTrialKeyAlreadyExists => {
                write!(f, "OPTIMIZATION_TRIAL_KEY_ALREADY_EXISTS")
            }
            Self::OptimizationTrialObservationAlreadyExists => {
                write!(f, "OPTIMIZATION_TRIAL_OBSERVATION_ALREADY_EXISTS")
            }
            Self::TracesFilterQueryParseError => write!(f, "TRACES_FILTER_QUERY_PARSE_ERROR"),
            Self::TraceNotFound => write!(f, "TRACE_NOT_FOUND"),
            Self::SpanNotFound => write!(f, "SPAN_NOT_FOUND"),
            Self::OcsfNotEnabled => write!(f, "OCSF_NOT_ENABLED"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
