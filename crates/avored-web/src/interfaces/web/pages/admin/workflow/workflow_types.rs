use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowEvent {
    #[default]
    Created,
    Updated,
}

impl WorkflowEvent {
    pub const ALL: [WorkflowEvent; 2] = [WorkflowEvent::Created, WorkflowEvent::Updated];

    pub fn as_str(&self) -> &'static str {
        match self {
            WorkflowEvent::Created => "created",
            WorkflowEvent::Updated => "updated",
        }
    }
}

impl std::fmt::Display for WorkflowEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::str::FromStr for WorkflowEvent {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "created" => Ok(WorkflowEvent::Created),
            "updated" => Ok(WorkflowEvent::Updated),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowTrigger {
    pub entity_type: String,
    pub event: WorkflowEvent,
}

impl Default for WorkflowTrigger {
    fn default() -> Self {
        Self {
            entity_type: String::new(),
            event: WorkflowEvent::Created,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WorkflowAction {
    Webhook {
        url: String,
    },
    Email {
        template_id: String,
        recipient: String,
    },
}

impl WorkflowAction {
    pub fn default_webhook() -> Self {
        Self::Webhook { url: String::new() }
    }

    pub fn default_email() -> Self {
        Self::Email {
            template_id: String::new(),
            recipient: String::new(),
        }
    }

    pub fn action_type(&self) -> &'static str {
        match self {
            WorkflowAction::Webhook { .. } => "webhook",
            WorkflowAction::Email { .. } => "email",
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct WorkflowSummary {
    pub id: String,
    pub name: String,
    pub trigger: WorkflowTrigger,
    pub is_active: bool,
    #[serde(default)]
    pub actions: Vec<WorkflowAction>,
    pub created_at: String,
    pub updated_at: String,
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Deserialize)]
pub struct PaginatedWorkflowsResponse {
    pub data: Vec<WorkflowSummary>,
    pub pagination: WorkflowPagination,
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Deserialize)]
pub struct WorkflowPagination {
    pub total: u64,
    pub last_page: u64,
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWorkflowPayload {
    pub name: String,
    pub trigger: WorkflowTrigger,
    pub is_active: bool,
    pub actions: Vec<WorkflowAction>,
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateWorkflowPayload {
    pub name: String,
    pub trigger: WorkflowTrigger,
    pub is_active: bool,
    pub actions: Vec<WorkflowAction>,
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetWorkflowActivePayload {
    pub is_active: bool,
}
