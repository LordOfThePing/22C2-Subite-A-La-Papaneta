//! Events that happen during the execution of the ClientApp; the GUI has to handle them.
pub enum Event {
    UiConnectButtonClicked(String),
    UiSendMessageButtonClicked(String),
    UiLoginButtonClicked(String, String, String),
    MessageFromServer(String),
    UiShowChannelsButtonClicked,
    ListStartMessage,
    ListItemMessage(String),
    ListEndMessage,
    NoTopicMessage(String),
    UiPartChannelButtonClicked(String),
    UiNamesChannelButtonClicked(String),
    NamesMessage(String, String),
    MessageChannelButtonClicked(String),
    MessageFromChannel(String, String, String),
    MessageFromUser(String, String),
    UiSendMessageToChannel(String, String),
    UiSendMessageToServer(String),
    UiServerButtonClicked,
    CoudlntJoinChannelMessage(String, String),
    KickMessageFromServer(String)
}
