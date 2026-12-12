//! What an app's `use ui_spaces::prelude::*` brings in: the Space editor, the Space dot and the
//! Spaces handle, one `pub use` per name. Everything else is reached by its home path.

pub use crate::space_editor::SpaceEditor;
pub use crate::space_editor::colour::SpaceColour;
pub use crate::space_editor::dot::{DotFace, SpaceDot};
pub use crate::spaces::{Showing, SpacesHandle};
