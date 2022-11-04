pub enum Event {
    UiConnectButtonClicked(String),
    UiSendMessageButtonClicked(String),
    UiLoginButtonClicked(String, String),
    MessageFromServer(String),
    UiShowChannelsButtonClicked,
}
