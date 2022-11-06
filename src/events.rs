pub enum Event {
    UiConnectButtonClicked(String),
    UiSendMessageButtonClicked(String),
    UiLoginButtonClicked(String, String),
    MessageFromServer(String),
    UiShowChannelsButtonClicked,
    ListStartMessage,
    ListItemMessage(String),
    ListEndMessage,
<<<<<<< HEAD
=======
    NoTopicMessage(String)
>>>>>>> Channels joineados por el usuario a la izquierda de la GUI
}
