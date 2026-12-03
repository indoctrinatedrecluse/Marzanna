mod client;

use godot::prelude::*;

struct MarzannaExtension;

#[gdextension]
unsafe impl ExtensionLibrary for MarzannaExtension {}
