use leptos::prelude::*;
use cortel_core::{Message, Inbox};
#[cfg(feature = "ssr")]
use cortel_core::state::AppState;

#[cfg(feature = "ssr")]
async fn extract_state_and_verify(address: &str, token: Option<&str>) -> Result<AppState, ServerFnError> {
    use axum::Extension;
    use leptos_axum::extract;
    
    let Extension(state): Extension<AppState> = extract().await?;
    
    if !state.is_valid_address(address) {
        return Err(ServerFnError::Args("Invalid email address".to_string()));
    }

    if let Some(tkn) = token {
        if !state.verify_token(address, tkn) {
            return Err(ServerFnError::Args("Unauthorized access to this inbox".to_string()));
        }
    }
    
    Ok(state)
}

#[server(CreateInbox, "/api")]
pub async fn create_inbox(address: String) -> Result<Inbox, ServerFnError> {
    use axum::extract::ConnectInfo;
    use leptos_axum::extract;
    
    let ConnectInfo(addr): ConnectInfo<std::net::SocketAddr> = extract().await
        .unwrap_or(ConnectInfo(std::net::SocketAddr::from(([127, 0, 0, 1], 0))));

    let state = extract_state_and_verify(&address, None).await?;
    let inbox = state.create_inbox(address, Some(addr.ip())).map_err(|e| ServerFnError::new(e.to_string()))?;
    Ok(inbox)
}

#[server(GetMessages, "/api")]
pub async fn get_messages(address: String, token: String) -> Result<Vec<Message>, ServerFnError> {
    let state = extract_state_and_verify(&address, Some(&token)).await?;
    let messages = state.get_messages(&address);
    Ok(messages)
}

#[server(GetInboxDetails, "/api")]
pub async fn get_inbox_details(address: String, token: String) -> Result<Option<Inbox>, ServerFnError> {
    let state = extract_state_and_verify(&address, Some(&token)).await?;
    let inbox = state.get_inbox(&address);
    Ok(inbox)
}

#[server(DeleteMessage, "/api")]
pub async fn delete_message(address: String, token: String, msg_id: String) -> Result<(), ServerFnError> {
    let state = extract_state_and_verify(&address, Some(&token)).await?;
    state.delete_message(&address, &msg_id);
    Ok(())
}

#[server(DeleteInbox, "/api")]
pub async fn delete_inbox(address: String, token: String) -> Result<(), ServerFnError> {
    let state = extract_state_and_verify(&address, Some(&token)).await?;
    state.delete_inbox(&address);
    Ok(())
}

#[server(ClearInbox, "/api")]
pub async fn clear_inbox(address: String, token: String) -> Result<(), ServerFnError> {
    let state = extract_state_and_verify(&address, Some(&token)).await?;
    state.clear_inbox(&address);
    Ok(())
}

#[server(ExtendInbox, "/api")]
pub async fn extend_inbox(address: String, token: String) -> Result<(), ServerFnError> {
    let state = extract_state_and_verify(&address, Some(&token)).await?;
    state.extend_inbox(&address);
    Ok(())
}

#[server(GetDomains, "/api")]
pub async fn get_domains() -> Result<Vec<String>, ServerFnError> {
    use axum::Extension;
    use leptos_axum::extract;
    let Extension(state): Extension<AppState> = extract().await?;
    Ok((*state.domains).clone())
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct PublicConfig {
    pub site_name: String,
    pub domains: Vec<String>,
    pub brand_color: String,
    pub meta_description: String,
    pub inbox_ttl_hours: i64,
}

#[server(GetConfig, "/api")]
pub async fn get_config() -> Result<PublicConfig, ServerFnError> {
    use axum::Extension;
    use leptos_axum::extract;
    let Extension(state): Extension<AppState> = extract().await?;
    
    Ok(PublicConfig {
        site_name: cortel_core::get_site_name(),
        domains: (*state.domains).clone(),
        brand_color: cortel_core::get_brand_color(),
        meta_description: cortel_core::get_meta_description(),
        inbox_ttl_hours: cortel_core::get_inbox_ttl_hours(),
    })
}

#[server(GetGlobalStats, "/api")]
pub async fn get_global_stats() -> Result<cortel_core::Stats, ServerFnError> {
    use axum::Extension;
    use leptos_axum::extract;
    let Extension(state): Extension<AppState> = extract().await?;
    Ok(state.get_stats())
}

#[server(ValidateHistory, "/api")]
pub async fn validate_history(entries: Vec<(String, String)>) -> Result<Vec<String>, ServerFnError> {
    use axum::Extension;
    use leptos_axum::extract;
    
    let Extension(state): Extension<AppState> = extract().await?;
    
    let valid_addresses = entries.into_iter()
        .filter(|(addr, tkn)| state.verify_token(addr, tkn))
        .map(|(addr, _)| addr)
        .collect();
        
    Ok(valid_addresses)
}