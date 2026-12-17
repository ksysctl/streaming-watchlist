use serde::{Deserialize, Serialize};

use super::{Provider, Title};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Library {
    /// "Mis Servicios": the only providers the page shows.
    pub my_providers: Vec<Provider>,
    pub titles: Vec<Title>,
}
