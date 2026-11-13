use anthropic_messages::Url;
use anthropic_messages::{Auth, Client, Config, MessagesError, Secret};

#[test]
fn client_builds_for_both_auth_kinds() -> Result<(), MessagesError> {
    let mut config = Config::new(Auth::Bearer(Secret("token".to_owned())))?;
    config.base_url = Url::parse("http://127.0.0.1:8000/shim/")?;
    Client::new(config)?;
    Client::new(Config::new(Auth::ApiKey(Secret("sk-test".to_owned())))?)?;
    Ok(())
}

#[test]
fn bad_header_value_is_an_error() -> Result<(), MessagesError> {
    let built = Client::new(Config::new(Auth::ApiKey(Secret("bad\nkey".to_owned())))?);
    assert!(matches!(built, Err(MessagesError::Header(..))));
    Ok(())
}

#[test]
fn base_url_without_path_room_is_an_error() -> Result<(), MessagesError> {
    let mut config = Config::new(Auth::ApiKey(Secret("k".to_owned())))?;
    config.base_url = Url::parse("data:text/plain,x")?;
    assert!(matches!(
        Client::new(config),
        Err(MessagesError::CannotBeABase(..))
    ));
    Ok(())
}
