* connector: Abstraction over playback platforms. Provides a stream of playback events, and a way to affect playback
* controller: Controls playback of a playlist. Uses a controller to receive events from the playback platform and to update playback as necessary. There's one controller per user active at a time
* controller handle: A way to send commands and receive playback events from a controller
