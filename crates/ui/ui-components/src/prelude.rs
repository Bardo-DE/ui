//! What a consumer's `use ui_components::prelude::*` brings in: the names an app draws with, one `pub use` per
//! name. Everything else is reached by its home path (ARCHITECTURE.md section 6).

// Root and appearance
pub use crate::assembly::app_style::AppStyle;
pub use crate::assembly::ds::Ds;
pub use crate::root::surface::Surface;
pub use ui_style::appearance::accent::Accent;
pub use ui_style::appearance::icon_style::IconStyle;
pub use ui_style::appearance::motion::Motion;
pub use ui_style::appearance::theme::Theme;
pub use ui_style::appearance::transparency::Transparency;
pub use ui_style::appearance::appearance::Appearance;
pub use ui_style::appearance::material::Material;
pub use ui_style::appearance::motion::MotionLevel;
pub use ui_style::appearance::system::SystemSettings;
pub use ui_style::appearance::theme::Scheme;
pub use ui_style::scope::use_scope;
pub use ui_style::space::look::{Grain, SpaceLook};
pub use ui_style::space::provided::{use_space_frame, use_space_look};

// Vocabulary
pub use base_ids::Fraction;
pub use base_words::Word;
pub use ui_core::text::typed::TypedText;
pub use ui_core::vocab::Availability;
pub use ui_core::vocab::Check;
pub use ui_core::vocab::DropState;
pub use ui_core::vocab::HasPopup;
pub use ui_core::vocab::Percent;
pub use ui_core::vocab::Severity;
pub use ui_core::vocab::Shortcut;
pub use ui_core::vocab::ShortcutKey;

// Geometry
pub use ui_core::geometry::placement::Placement;
pub use ui_core::geometry::scale::Scale;
pub use ui_core::geometry::units::Point;
pub use ui_core::geometry::units::Px;
pub use ui_core::geometry::units::Rect;
pub use ui_core::geometry::units::Size;
pub use ui_style::tokens::hex::Alpha;

// Icons
pub use crate::components::content::icon_source::ExternalIcon;
pub use crate::components::content::icon_source::IconSource;
pub use crate::components::content::icon_view::IconView;
pub use crate::components::content::status::battery::BatteryGlyph;
pub use crate::components::content::status::bluetooth::BluetoothGlyph;
pub use crate::components::content::status::family::StatusState;
pub use crate::components::content::status::volume::VolumeGlyph;
pub use crate::components::content::status::wifi::WifiGlyph;
pub use ui_style::icon::Icon;
pub use ui_style::icon::file_kind::{ExtLabel, FileKind, FolderKind};
pub use ui_style::icon::file_tint::FileIconStyle;
pub use ui_style::icon::render::IconSize;
pub use ui_style::icon::style::GlyphStyle;

// Progress and pending work
pub use crate::components::controls::progress::model::Progress;
pub use crate::components::controls::progress::model::ProgressStyle;
pub use crate::components::controls::progress::view::ProgressIndicator;
pub use ui_motion::detail::operation::Operation;
pub use ui_motion::detail::operation::PendingToken;

// Menus
pub use crate::components::menus::menu::cursor::MenuCursor;

// Fields
pub use crate::components::chrome::column::model::{ColumnAlign, ColumnExtent};
pub use crate::components::chrome::column::view::Column;
pub use crate::components::editor::raw_keys::RawKeySurface;
pub use crate::components::editor::surface::EditSurface;
pub use crate::components::fields::fact_list::{Fact, FactList};
pub use crate::components::fields::shortcut_field::ShortcutField;
pub use crate::components::fields::shortcut_field_model::{ShortcutClash, ShortcutRecorded};
pub use crate::components::fields::text_field::TextField;
pub use crate::components::fields::text_field_focus::FieldFocus;
pub use crate::components::fields::text_field_model::Validity;
pub use crate::components::fields::text_field_model::{FieldKind, FieldText};
pub use crate::components::forms::form::Form;
pub use crate::components::forms::form_section::FormSection;
pub use crate::components::forms::icon_tile::{IconTile, TileFace};
pub use crate::components::forms::pane_stack::header::PageHeader;
pub use crate::components::forms::pane_stack::path::PanePath;
pub use crate::components::forms::pane_stack::stack::PaneStack;

// Keys as actions
pub use crate::keys::{
    KeySource, Keys, on_action, use_keys, use_keys_provider, use_platform, use_register,
    use_register_actions,
};

// Overlays
pub use crate::components::content::tip_text::TipText;
pub use crate::components::controls::icon_button_group::IconButtonGroup;
pub use crate::components::overlays::alert::{Alert, AlertColumn};
pub use crate::components::overlays::banner_action_row::BannerActionRow;
pub use crate::components::overlays::drag_ghost::DragGhost;
pub use crate::components::overlays::fade::Fade;
pub use crate::components::overlays::hover_card::HoverCard;
pub use crate::components::overlays::inline_banner::InlineBanner;
pub use crate::components::overlays::loadable::Loadable;
pub use crate::components::overlays::loadable::Phase;
pub use crate::components::overlays::pinned_bar::{PinEdge, PinnedBar};
pub use crate::components::overlays::popover::Popover;
pub use crate::components::overlays::sheet::Sheet;
pub use crate::components::overlays::sheet_actions::SheetActions;
pub use crate::components::overlays::skeleton::Skeleton;
pub use crate::components::overlays::skeleton::SkeletonShape;
pub use crate::components::overlays::skeleton_row::SkeletonLines;
pub use crate::components::overlays::skeleton_row::SkeletonRow;
pub use crate::components::overlays::styles_off_notice::StylesOffNotice;
pub use crate::components::overlays::toast::use_toasts;
pub use crate::components::overlays::tooltip::Tooltip;
pub use crate::stack::host::use_overlays;

// Lists and content
pub use crate::components::content::avatar::Avatar;
pub use crate::components::content::file_icon::{FileIcon, FileIconChoice};
pub use crate::components::content::image_source::ImageSource;
pub use crate::components::content::pdf_thumb::PdfThumb;
pub use crate::components::content::picture::{Picture, PictureShape};
pub use crate::components::content::provider_mark::ProviderMark;
pub use crate::components::content::text_runs::RunTone;
pub use crate::components::content::text_runs::TextLine;
pub use crate::components::content::text_runs::TextRun;
pub use crate::components::lists::emoji_grid::grid::EmojiGrid;
pub use crate::components::lists::list::list::List;
pub use crate::components::lists::list::model::ListItem;
pub use crate::components::lists::preview::pane::PreviewPane;
pub use crate::components::lists::row::accessory::Accessory;
pub use crate::components::lists::row::action::RowAction;
pub use crate::components::lists::row::chord::RowChord;
pub use crate::components::lists::row::leading::RowLeading;
pub use crate::components::lists::row::row::Row;
pub use crate::components::lists::section_header::HeaderAction;
pub use crate::components::lists::section_header::SectionHeader;
pub use crate::components::lists::table::look::TableLook;

// Spaces
pub use crate::components::app::space_editor::SpaceEditor;
pub use crate::components::app::space_editor::colour::SpaceColour;
pub use crate::components::app::space_editor::dot::{DotFace, SpaceDot};

// Chrome
pub use crate::components::chrome::path_control::model::{PathPart, PathSegment};
pub use crate::components::chrome::path_control::view::PathControl;
pub use crate::components::chrome::status_bar::StatusBar;
pub use crate::components::chrome::status_bar_model::item_count_text;
pub use crate::components::chrome::window_frame::WindowFrame;
pub use crate::window::host::WindowHost;
pub use crate::window::icon::WindowIcon;
pub use crate::window::vocab::ResizeEdge;
pub use crate::window::vocab::WindowState;

// Motion
pub use ui_motion::anim::Anim;
pub use ui_motion::detail::cue::Cue;
pub use ui_motion::detail::detailed::Detailed;
pub use ui_motion::detail::moment::Moment;
pub use ui_motion::detail::use_detail::use_detail;
pub use ui_motion::epoch::Epoch;
pub use ui_motion::symbol::effect::{LoopEffect, OnceEffect, SymbolEffect, TransitionEffect};
pub use ui_motion::symbol::view::Symbol;

// Host
pub use crate::focus::press_focus::FocusOnPressScope;
pub use crate::host::document::DocumentHost;
pub use crate::host::document::use_document_host;
pub use crate::host::focused::Focused;
pub use crate::host::measure::Measured;
pub use crate::host::signals::HostSignals;
pub use crate::spell::service::SpellService;
pub use crate::window::host::HostWindow;

// Controls, menus and root pieces a consumer draws that the groups above omit
pub use crate::components::app::spaces::{Showing, SpacesHandle};
pub use crate::components::content::label::Label;
pub use crate::components::controls::button::Button;
pub use crate::components::controls::choice::Choice;
pub use crate::components::controls::radio_group::RadioGroup;
pub use crate::components::controls::segmented::SegmentedControl;
pub use crate::components::controls::slider::Slider;
pub use crate::components::controls::toggle::Toggle;
pub use crate::components::menus::item::item::{MenuImage, MenuItem, MenuSwatch, SwatchRow};
pub use crate::components::menus::item::text::{ItemText, Marks};
pub use crate::components::menus::menu::hung::{Hung, PanelWidth};
pub use crate::components::menus::menu::menu::Menu;
pub use crate::components::menus::menu::placement::MenuPlacement;
pub use crate::components::menus::palette::command_palette::CommandPalette;
pub use crate::components::menus::palette::machine::model::{
    PaletteIn, PaletteIndex, PaletteMove, PaletteOut, PaletteParams, PaletteState,
};
pub use crate::components::menus::palette::palette_close::PaletteClose;
pub use crate::components::menus::palette::palette_host::CommandPaletteHost;
pub use crate::components::menus::pick_list::PickList;
pub use crate::components::menus::pull_down_button::{PullDownButton, PullDownFace};
pub use crate::components::menus::search::model::{
    CardPlace, Panel, SearchCursor, SuggestionSection, SuggestionsPresent,
};
pub use crate::components::menus::search::view::SearchField;
pub use crate::components::overlays::empty_state::EmptyState;
pub use crate::components::overlays::flow::Flow;
pub use crate::components::overlays::side_panel::SidePanel;
pub use crate::components::overlays::spaces_bar::{
    BarLayout, BarSpaceKey, SpaceRects, SpaceTile, SpacesBar,
};
pub use crate::root::chrome::RootChrome;
pub use crate::root::common::Common;
pub use crate::root::extent::RootExtent;
pub use ui_motion::settle::settle;
pub use ui_motion::timer::use_motion_timer;
pub use ui_style::appearance::resolve::resolve;
pub use ui_style::tokens::delay::TipDelay;
