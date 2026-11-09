//! Spacing, radii and component dimensions (logical pixels).

/// Node width shared by every context and agent node.
pub const NODE_WIDTH: f32 = 216.0;
pub const NODE_RADIUS: f32 = 10.0;
pub const NODE_PADDING: f32 = 10.0;
pub const NODE_HEADER: f32 = 40.0;
pub const NODE_GAP: f32 = 14.0;
/// Least distance a node keeps from whatever it is placed against (other
/// nodes, the composer, the sidebar).
pub const NODE_CLEARANCE: f32 = 10.0;

pub const WELL_RADIUS: f32 = 8.0;
pub const ROW_HEIGHT: f32 = 30.0;
pub const ROW_GAP: f32 = 7.0;
pub const ROW_RADIUS: f32 = 7.0;
/// A reply's fenced code block: padding inside its panel and the panel's
/// opacity (the body colour at that strength).
pub const CODE_BLOCK_PAD: f32 = 10.0;
pub const CODE_BLOCK_FILL: f32 = 0.06;
/// A reply's table: cell padding, the narrowest a column may get and the
/// strength of its rules (the body colour at that opacity).
pub const TABLE_PAD_X: f32 = 12.0;
pub const TABLE_PAD_Y: f32 = 7.0;
pub const TABLE_MIN_COLUMN: f32 = 56.0;
pub const TABLE_RULE: f32 = 0.12;

pub const CHIP_HEIGHT: f32 = 32.0;
/// Space between the "Centre" button and the canvas's bottom edge.
pub const RECENTRE_MARGIN: f32 = 24.0;
/// How much a tinted chip's fill leans toward its tint.
pub const CHIP_TINT: f32 = 0.16;
pub const CHIP_RADIUS: f32 = 7.0;
/// How far a keyboard-focus ring reaches outside its button.
pub const FOCUS_RING: f32 = 3.0;
pub const SEND_SIZE: f32 = 33.0;

pub const ICON_SMALL: f32 = 12.0;
/// Node header glyph: its size, its centre and the title's left edge
/// (both from the node's left).
pub const HEADER_ICON: f32 = 16.0;
pub const HEADER_ICON_X: f32 = 23.0;
pub const HEADER_TITLE_X: f32 = 38.0;
/// Gap between a row's leading icon and its label.
pub const ROW_ICON_GAP: f32 = 6.0;
/// The branch row's glyph sits closer to its label.
pub const BRANCH_ICON_GAP: f32 = 5.0;
/// Skill rows carry larger, more spaced glyphs.
pub const SKILL_ICON: f32 = 17.5;
/// The bolt is a taller glyph than the parcel, so it is drawn smaller.
pub const SKILL_BOLT: f32 = 16.0;
pub const SKILL_ICON_GAP: f32 = 14.0;
/// Rows a paged node shows at once (the Skills carousel).
pub const PAGE_ROWS: usize = 5;
/// The pager row under a paged node's rows: `‹ 2 / 6 ›`.
pub const PAGER_HEIGHT: f32 = 22.0;
/// Wheel travel that flips one page.
pub const PAGE_FLIP: f32 = 60.0;
pub const ICON: f32 = 14.0;
pub const ICON_LARGE: f32 = 16.0;

/// Agent card role tile and its glyph.
pub const ROLE_TILE_RADIUS: f32 = 5.0;
pub const ROLE_ICON: f32 = 18.0;

/// The tooltip over a shortened label: its widest line before wrapping,
/// padding around the text, corner radius and gap below the pointer.
pub const TOOLTIP_MAX_WIDTH: f32 = 360.0;
pub const TOOLTIP_PADDING: (f32, f32) = (8.0, 5.0);
pub const TOOLTIP_RADIUS: f32 = 6.0;
pub const TOOLTIP_GAP: f32 = 16.0;
/// How close a tooltip comes to the window's edges.
pub const TOOLTIP_MARGIN: f32 = 8.0;

pub const BADGE_HEIGHT: f32 = 16.0;
pub const BADGE_RADIUS: f32 = 4.5;
/// Horizontal padding around a badge's text.
pub const BADGE_PADDING: f32 = 5.0;

/// Remove badge on a reference tile: knob radius, the dark scrim ring
/// behind it (so it reads over any image) and its glyph.
pub const TILE_REMOVE_RADIUS: f32 = 9.0;
pub const TILE_REMOVE_SCRIM: f32 = 3.0;
pub const TILE_REMOVE_GLYPH: f32 = 12.0;
pub const TILE_REMOVE_INSET: f32 = 4.0;
/// The composer's input well, inset from the composer's left edge; the
/// header's emote lines up with it.
pub const WELL_INSET: f32 = 11.0;
/// The emote in the composer header: the ring's width.
pub const COMPOSER_EMOTE: f32 = 24.0;
/// The thought-orb's tile (the ask card still frames one).
pub const ORB_TILE: (f32, f32) = (49.0, 27.0);
/// Model mark in the composer header.
pub const BURST: f32 = 14.0;
/// Glyphs on the composer's square buttons and chips.
pub const CONTROL_ICON: f32 = 18.0;
pub const CHIP_ICON: f32 = 15.0;
/// Send button and its stop / arrow glyph.
pub const SEND_GLYPH: f32 = 22.0;

pub const COMPOSER_WIDTH: f32 = 440.0;
pub const COMPOSER_HEIGHT: f32 = 190.0;
/// Lines of input visible at once; longer text scrolls.
pub const INPUT_LINES: f32 = 4.0;
/// Input lines that span the well's full width; the rest sit beside the
/// mic notch, inset from the left by `INPUT_INSET`.
pub const INPUT_FULL_LINES: usize = 2;
pub const INPUT_INSET: f32 = 28.0;

/// The ask card that takes the composer's place while an agent waits: its
/// header matches the composer's, its well pads text like the input, and
/// option rows carry a label over a one-line description.
pub const ASK_HEADER: f32 = 46.0;
pub const ASK_INSET: f32 = 11.0;
pub const ASK_WELL_PADDING: f32 = 13.0;
/// Longest subject (a command, a path) before it is cut, in lines.
pub const ASK_SUBJECT_LINES: f32 = 5.0;
pub const ASK_OPTION: f32 = 42.0;
pub const ASK_OPTION_GAP: f32 = 4.0;
/// The digit key tile leading each option.
pub const ASK_KEY: f32 = 20.0;
pub const ASK_FOOTER_GAP: f32 = 9.0;
pub const ASK_BUTTON_GAP: f32 = 8.0;
/// How far the card rises as it appears.
pub const ASK_RISE: f32 = 10.0;

/// Connector stroke half-width, corner radius and the fillet where a
/// connector melts into a node.
pub const CONNECTOR_RADIUS: f32 = 3.5;
pub const CONNECTOR_CORNER: f32 = 10.0;
pub const CONNECTOR_FILLET: f32 = 7.0;
/// Radius of the droplet a connector carries at its tip while growing.
pub const CONNECTOR_TIP: f32 = 6.0;
/// How far surfaces melt into each other.
pub const GOO: f32 = 7.0;

/// Horizontal gaps between the composer and the side columns.
pub const COLUMN_NEAR: f32 = 62.0;
/// Gap between a node and the one hanging off it (the pull request).
pub const BESIDE_GAP: f32 = 38.0;
pub const COLUMN_FAR: f32 = 112.0;
/// Side columns and connector ports are centred this far below the
/// composer's top edge (level with the input well).
pub const STACK_CENTER: f32 = 93.5;
/// Distance between connector ports on a composer edge.
pub const PORT_SPACING: f32 = 21.5;
/// Where connectors turn: the innermost trunk's distance from the composer
/// and the step between nested trunks.
pub const TRUNK_INSET: f32 = 30.0;
pub const TRUNK_STEP: f32 = 21.0;
/// Gap between the composer and the research node below it.
pub const RESEARCH_GAP: f32 = 30.0;

/// Research rows: the tile behind each source's kind glyph.
pub const RESEARCH_TILE: f32 = 19.5;
pub const RESEARCH_TILE_RADIUS: f32 = 5.0;
pub const RESEARCH_GLYPH: f32 = 13.0;

pub const TRANSCRIPT_WIDTH: f32 = 436.0;
/// The sheet showing a sub-agent's session: a transcript column wide.
pub const AGENT_SHEET_WIDTH: f32 = TRANSCRIPT_WIDTH + NODE_PADDING * 2.0;
pub const AGENT_SHEET_HEIGHT: f32 = 480.0;
/// Expanded step list under a reply's status line.
pub const STEP_ROW: f32 = 24.0;
pub const STEP_INSET: f32 = 10.0;
pub const STEP_RAIL: f32 = 1.5;
/// An opened step's output: line height, padding, and the lines kept.
pub const STEP_OUTPUT_LINE: f32 = 15.0;
pub const STEP_OUTPUT_PAD: f32 = 6.0;
pub const STEP_OUTPUT_LINES: usize = 12;

/// The notice pinned above the canvas.
pub const NOTICE_PADDING: f32 = 12.0;
pub const NOTICE_TOP: f32 = 18.0;

/// The Settings gear at the foot of the sidebar: the strip it owns below
/// the timeline and its hit size.
pub const SETTINGS_FOOTER: f32 = 48.0;
pub const SETTINGS_BUTTON: f32 = 28.0;
/// Space between the buttons at the sidebar's foot.
pub const SETTINGS_BUTTON_GAP: f32 = 6.0;

/// The Settings screen: the column of sections at the left, one of its
/// rows, and the widest the pane's column grows, centred in what is left.
pub const SETTINGS_NAV_WIDTH: f32 = 200.0;
pub const SETTINGS_NAV_ROW: f32 = 30.0;
pub const SETTINGS_NAV_GAP: f32 = 2.0;
pub const SETTINGS_CONTENT_WIDTH: f32 = 600.0;
/// Space above the pane's title, and between its caption and the first group.
pub const SETTINGS_TOP: f32 = 8.0;
pub const SETTINGS_INTRO_GAP: f32 = 24.0;

/// Settings forms: a card of rows under an optional heading. A row with a
/// detail line is taller; groups stand apart by the gap.
pub const FORM_HEADING: f32 = 30.0;
pub const FORM_ROW: f32 = 48.0;
pub const FORM_ROW_DETAILED: f32 = 60.0;
pub const FORM_ROW_PADDING: f32 = 16.0;
pub const FORM_CARD_RADIUS: f32 = 12.0;
pub const FORM_GROUP_GAP: f32 = 24.0;
/// A value typed in place at a form row's right.
pub const FORM_FIELD_WIDTH: f32 = 260.0;
pub const FORM_FIELD_HEIGHT: f32 = 30.0;
/// A sheet's field under a form: its caption line, and the gap after it.
pub const FORM_FIELD_LABEL: f32 = 22.0;
pub const FORM_FIELD_GAP: f32 = 12.0;
/// Between two buttons under a form.
pub const FORM_SHEET_BUTTON_GAP: f32 = 8.0;
/// A QR code to pair a phone: its side (quiet zone included) and corners.
pub const QR_SIDE: f32 = 184.0;
pub const QR_RADIUS: f32 = 10.0;
/// A form's multi-line field (a routine's brief).
pub const FORM_FIELD_MULTILINE: f32 = 148.0;
/// The unread dot on a sidebar footer button, and how far it sits inside
/// the button's corner.
pub const FOOTER_DOT_RADIUS: f32 = 3.5;
pub const FOOTER_DOT_INSET: f32 = 5.0;
/// Between a row's title and its control.
pub const FORM_COLUMN_GAP: f32 = 16.0;
/// An image before a row's title (an application's icon), and the room
/// after it.
pub const FORM_ICON: f32 = 28.0;
pub const FORM_ICON_GAP: f32 = 12.0;

/// The stroke of glyphs drawn in code (the browser's expand arrows and
/// spinner), as thick as the icon set's (1.5 on its 24 grid).
pub const GLYPH_STROKE: f32 = 1.5 * ICON / 24.0;

/// The on/off switch: its track and the inset of its knob.
pub const SWITCH_WIDTH: f32 = 32.0;
pub const SWITCH_HEIGHT: f32 = 19.0;
pub const SWITCH_INSET: f32 = 2.0;

/// The session timeline sidebar, fixed to the window's left edge. It is as
/// narrow as its titles allow, within these bounds.
pub const SIDEBAR_MIN_WIDTH: f32 = 160.0;
pub const SIDEBAR_MAX_WIDTH: f32 = 230.0;
/// Nodes pan under the sidebar, fading, but the content's right edge stops
/// this far beside it, so the canvas never disappears behind it.
pub const SIDEBAR_KEEP: f32 = 160.0;
/// Where the timeline starts below the title bar strip.
pub const TIMELINE_TOP: f32 = 52.0;
/// The window's title strip (traffic lights live in it): full-window
/// screens start below it.
pub const TITLEBAR_HEIGHT: f32 = 28.0;
/// Row pitch, and the hovered row's height and radius.
pub const TIMELINE_ROW: f32 = 38.0;
pub const TIMELINE_ROW_HEIGHT: f32 = 32.0;
pub const TIMELINE_ROW_RADIUS: f32 = 8.0;
/// Horizontal inset of the hovered row from the sidebar edges.
pub const TIMELINE_ROW_INSET: f32 = 8.0;
/// Rail x of day groups (outer) and sessions (inner), and label offsets.
pub const TIMELINE_GROUP_X: f32 = 24.0;
pub const TIMELINE_ITEM_X: f32 = 40.0;
pub const TIMELINE_LABEL_GAP: f32 = 14.0;
/// Space kept at a row's end for the archive glyph.
pub const TIMELINE_TRAILING: f32 = 36.0;
/// Space under the last row.
pub const TIMELINE_BOTTOM: f32 = 16.0;
/// Space between a row's title and its ⌘ hint, shown while ⌘ is held.
pub const TIMELINE_SHORTCUT_GAP: f32 = 8.0;
pub const TIMELINE_DOT_RADIUS: f32 = 3.25;
/// Half-width of the rail; the S-bend between the two rails is two
/// quarter arcs whose radius is half the distance between them.
pub const TIMELINE_RAIL_RADIUS: f32 = 0.75;
/// How far below a row the bend to the other rail starts.
pub const TIMELINE_BEND_GAP: f32 = 8.0;

/// The reference viewer: space kept between the open image and the window
/// edges, its corner radius, the square a non-image file opens into, and
/// how far its close knob sits from the window's top-right corner.
pub const VIEWER_MARGIN: f32 = 48.0;
pub const VIEWER_RADIUS: f32 = 12.0;
pub const VIEWER_FILE: f32 = 220.0;
pub const VIEWER_CLOSE_INSET: f32 = 22.0;

/// The Context node's usage grid: one dot per percent of the window.
pub const USAGE_COLUMNS: usize = 20;
pub const USAGE_ROWS: usize = 5;
pub const USAGE_DOT_GAP: f32 = 3.0;
/// Padding of the well around the grid.
pub const USAGE_WELL_PADDING: f32 = 10.0;
/// One line of the Context node's legend, and its swatch.
pub const LEGEND_ROW: f32 = 17.0;
pub const LEGEND_SWATCH: f32 = 6.0;

/// A note on the Notes node: its radius, the band across its top, the
/// padding inside, the gap between notes, the checkbox and the most lines
/// it shows below its title (the rest is counted).
pub const NOTE_RADIUS: f32 = 9.0;
pub const NOTE_BAND: f32 = 7.0;
pub const NOTE_PADDING: f32 = 9.0;
pub const NOTE_GAP: f32 = 8.0;
pub const NOTE_CHECK: f32 = 12.0;
/// A paper swatch at the foot of a note being written, and the gap between two.
pub const NOTE_SWATCH: f32 = 14.0;
pub const NOTE_SWATCH_GAP: f32 = 6.0;
pub const NOTE_MAX_LINES: usize = 6;
/// Lines an edited note always has room for.
pub const NOTE_MIN_EDIT_LINES: usize = 3;

/// The Memory node's graph well: its height in the node and its padding;
/// dots by kind of memory (episodic smallest) and the line width.
pub const MEMORY_GRAPH_HEIGHT: f32 = 132.0;
pub const MEMORY_GRAPH_PADDING: f32 = 12.0;
pub const MEMORY_DOT: [f32; 3] = [3.0, 4.2, 3.6];
pub const MEMORY_LINE: f32 = 0.7;
/// The graph's outline is this much wider than tall; dots grow up to this
/// factor when the graph has room (the explorer).
pub const MEMORY_GRAPH_ASPECT: f32 = 1.35;
pub const MEMORY_DOT_MAX_SCALE: f32 = 2.0;
/// A memory's dot grows by this much while selected or freshly learned.
pub const MEMORY_DOT_GROW: f32 = 2.2;
/// The memory explorer: its margin inside the canvas area, the share of
/// its width the graph takes, and the gap beside the list.
pub const MEMORY_EXPLORER_MARGIN: f32 = 28.0;
pub const MEMORY_EXPLORER_GRAPH: f32 = 0.55;
pub const MEMORY_EXPLORER_GAP: f32 = 20.0;
/// One memory in the explorer's list: line height of its text and the
/// space around it.
pub const MEMORY_ITEM_PADDING: f32 = 10.0;
pub const MEMORY_ITEM_GAP: f32 = 6.0;
/// The Memory node's search field.
pub const MEMORY_SEARCH: f32 = 36.0;
/// Space between the kinds of the memory legend.
pub const MEMORY_LEGEND_GAP: f32 = 18.0;
/// How far the memory graph zooms out and in.
pub const MEMORY_ZOOM: (f32, f32) = (0.6, 4.0);

// A brand tile (a plugin's or provider's artwork).
/// Tile corner radius and mark size, as fractions of the tile's width.
pub const STORE_TILE_RADIUS: f32 = 0.225;
pub const STORE_MARK: f32 = 0.54;
/// Official artwork keeps its native padding and colours.
pub const STORE_BRAND_MARK: f32 = 0.8;
pub const STORE_MONOGRAM: f32 = 0.46;

// Skill and account tokens highlighted in the composer.
/// Room inside the pill, either side of the token.
pub const TOKEN_PAD: f32 = 5.0;
pub const TOKEN_RADIUS: f32 = 7.0;
pub const TOKEN_MARK: f32 = 14.0;
/// Between the mark and the token's name.
pub const TOKEN_MARK_GAP: f32 = 4.0;
/// Height of the mark's centre above the baseline, in em: half of Inter's
/// cap height, so the mark lines up with the token's letters.
pub const TOKEN_MARK_RISE: f32 = 0.364;
/// Added to the spaces around a token, so the pill keeps clear of its words.
pub const TOKEN_SPACE: f32 = 4.0;
/// Opacity of the token's accent behind it.
pub const TOKEN_FILL: f32 = 0.18;

// Full-window screens (review, plugins).
pub const SCREEN_HEADER: f32 = 56.0;
/// Space between the window's edges and a screen's content.
pub const SCREEN_PADDING: f32 = 12.0;
pub const SCREEN_TITLE_GAP: f32 = 16.0;
pub const SCREEN_ACTION_GAP: f32 = 8.0;

// Get Started (first launch).
/// Width of the column of features.
pub const GET_STARTED_WIDTH: f32 = 520.0;
/// The sign-in screen's column, and the space between its parts.
pub const SIGN_IN_WIDTH: f32 = 480.0;
pub const SIGN_IN_GAP: f32 = 12.0;
/// The update screen: its column, the emote, the progress bar.
pub const UPDATE_WIDTH: f32 = 340.0;
pub const UPDATE_EMOTE: f32 = 72.0;
pub const UPDATE_BAR: f32 = 5.0;
/// An indeterminate bar's moving segment, as a share of the track.
pub const UPDATE_BAR_SEGMENT: f32 = 0.22;
pub const UPDATE_GAP: f32 = 10.0;
/// The emote's ring above the title.
pub const GET_STARTED_EMOTE: f32 = 58.0;
pub const GET_STARTED_EMOTE_GAP: f32 = 26.0;
/// From the title to the first feature.
pub const GET_STARTED_TITLE_GAP: f32 = 40.0;
/// A feature's tile, its glyph and the space before its text.
pub const GET_STARTED_TILE: f32 = 42.0;
pub const GET_STARTED_TILE_RADIUS: f32 = 10.0;
pub const GET_STARTED_GLYPH: f32 = 21.0;
pub const GET_STARTED_TEXT_GAP: f32 = 16.0;
/// A feature's card: the room inside it and between cards; the pill it
/// grows from at its tile; how little neighbouring cards melt together.
pub const GET_STARTED_CARD_PADDING: f32 = 14.0;
pub const GET_STARTED_ROW_GAP: f32 = 12.0;
pub const GET_STARTED_CARD_PILL: (f32, f32) = (44.0, 24.0);
pub const GET_STARTED_CARD_SMOOTH: f32 = 2.0;
/// From the last card to the button.
pub const GET_STARTED_ACTION_GAP: f32 = 40.0;
pub const GET_STARTED_BUTTON: (f32, f32) = (196.0, 34.0);
/// How far each part rises while it resolves.
pub const GET_STARTED_RISE: f32 = 10.0;
/// The intro's cast: glyph size, the emote among them, the distance
/// between their centres and below "Welcome aboard"; the trails' dots.
pub const GET_STARTED_CAST_GLYPH: f32 = 30.0;
pub const GET_STARTED_CAST_EMOTE: f32 = 44.0;
pub const GET_STARTED_CAST_SPACING: f32 = 96.0;
pub const GET_STARTED_CAST_GAP: f32 = 64.0;
/// A glyph's size when it starts popping in, as a share of its full size.
pub const GET_STARTED_CAST_FROM: f32 = 0.55;
pub const GET_STARTED_TRAIL_DOTS: usize = 5;
pub const GET_STARTED_TRAIL_DOT: f32 = 1.7;
/// Extra side padding of a screen's content under its header (the plugin store).
pub const SCREEN_CONTENT_INSET: f32 = 32.0;

/// Most of a row's width a `Select` value may take before it is cut.
pub const ROW_SELECT_SHARE: f32 = 0.45;

// Browser card.
pub const BROWSER_WIDTH: f32 = 680.0;
/// The page itself, below the toolbar (which takes the header's row).
pub const BROWSER_PAGE_HEIGHT: f32 = 420.0;
/// A toolbar button (square) and the address bar's height.
pub const BROWSER_BUTTON: f32 = 28.0;
/// Between toolbar buttons.
pub const BROWSER_BUTTON_GAP: f32 = 2.0;
/// From the buttons to the address, and from the address to its text.
pub const BROWSER_ADDRESS_GAP: f32 = 8.0;
/// Room kept around the card when the canvas glides to show it.
pub const BROWSER_REVEAL_MARGIN: f32 = 24.0;
/// Sideways travel (logical px) of two fingers that steps a page back or forward.
pub const PAGE_SWIPE_TRAVEL: f32 = 120.0;
/// The expanded browser: its margin to the window's edges, its top (below
/// the window's buttons).
pub const BROWSER_EXPANDED_INSET: f32 = 24.0;
pub const BROWSER_EXPANDED_TOP: f32 = 40.0;
/// The pill of dots over a loading page (width, height).
pub const BROWSER_LOADING: (f32, f32) = (44.0, 24.0);

/// The status button (a pill): its height, side padding, the gap between
/// its glyph and label, and how strong the success tint and rim are once
/// done.
pub const STATUS_BUTTON_HEIGHT: f32 = 28.0;
pub const STATUS_BUTTON_PADDING: f32 = 12.0;
pub const STATUS_BUTTON_GAP: f32 = 6.0;
pub const STATUS_DONE_TINT: f32 = 0.14;
pub const STATUS_DONE_BORDER: f32 = 0.35;
