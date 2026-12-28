pub mod anthropic;
pub mod generic;
pub mod openai;

use crate::config::ProviderConfig;
use crate::usage::Provider;

pub fn build_provider(cfg: &ProviderConfig) -> Box<dyn Provider> {
    Box::new(generic::GenericProvider::new(cfg.clone()))
}
