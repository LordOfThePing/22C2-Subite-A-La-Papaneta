pub enum Event {
    UiConnectButtonClicked(String),
    UiSendMessageButtonClicked(String),
    UiLoginButtonClicked(String, String),
    MessageFromServer(String),
    UiShowChannelsButtonClicked,
    ListStartMessage,
    ListItemMessage(String),
    ListEndMessage,
    NoTopicMessage(String),
    UiPartChannelButtonClicked(String),
    UiNamesChannelButtonClicked(String),
    NamesMessage(String, String),
}
