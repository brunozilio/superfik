//! Timing tokens (seconds). Motion is quick and physical: things grow out
//! of what spawned them and settle without bouncing around.

use superfik_motion::Easing;

/// Popover: stem grows, blob widens, content resolves from blur.
pub const POPOVER_OPEN: f32 = 0.52;
pub const POPOVER_CLOSE: f32 = 0.28;
/// The other nodes fading away while a picker is open, and back.
pub const FOCUS_IN: f32 = 0.24;
pub const FOCUS_OUT: f32 = 0.32;
/// Node entering or leaving the canvas.
pub const NODE_ENTER: f32 = 0.55;
pub const NODE_EXIT: f32 = 0.38;
/// Label morph (e.g. model name change).
pub const MORPH: f32 = 0.32;
/// A streamed word resolving from blur.
pub const WORD_REVEAL: f32 = 0.42;
pub const WORD_STAGGER: f32 = 0.028;
/// A node swapping its content (the skill picker becoming the Skills card).
pub const CONTENT_SWAP: f32 = 0.4;
/// A paged node's rows sliding to the next page.
pub const PAGE_SLIDE: f32 = 0.32;
/// A sent message flying from the composer into the conversation.
pub const SEND_FLY: f32 = 0.45;
/// A step row resolving in when the step list opens.
pub const STEP_REVEAL: f32 = 0.32;
pub const STEP_STAGGER: f32 = 0.035;
/// One full turn of the Ultracode hue cycle.
pub const ULTRA_CYCLE: f32 = 6.25;
/// The emote's face settling into a new state, how often it blinks and
/// how long a blink lasts, and how long the thumbs up stays after a run.
pub const EMOTE_MORPH: f32 = 0.45;
pub const EMOTE_BLINK_PERIOD: f32 = 4.3;
pub const EMOTE_BLINK: f32 = 0.16;
pub const EMOTE_DONE_HOLD: f32 = 6.0;
/// How often the Dock tile is redrawn while the emote moves, and while a
/// mark merely pulses.
pub const EMOTE_DOCK_LIVE: f32 = 0.1;
pub const EMOTE_DOCK_CALM: f32 = 0.25;
/// The reference viewer growing out of its tile over the whole window,
/// and shrinking back into it.
pub const VIEWER_OPEN: f32 = 0.46;
pub const VIEWER_CLOSE: f32 = 0.3;
/// Get Started, an intro then the cards (seconds from opening). The window
/// darkens; "Welcome aboard" resolves word by word; the cast (coffee, the
/// emote, a person, a loop) pops in, joined by trails of dots; the cast
/// leaves while the emote flies up to sit above the title and the stage
/// lightens into the canvas; then the title, each card growing from a pill
/// and resolving its content, and Continue. It fades away on Continue.
pub const GET_STARTED_DARKEN: f32 = 0.7;
pub const GET_STARTED_WELCOME_AT: f32 = 0.55;
pub const GET_STARTED_WORD_STAGGER: f32 = 0.14;
pub const GET_STARTED_WORD_REVEAL: f32 = 0.6;
pub const GET_STARTED_CAST_AT: f32 = 1.5;
pub const GET_STARTED_CAST_STAGGER: f32 = 0.24;
pub const GET_STARTED_CAST_POP: f32 = 0.55;
/// A trail's dots drawing from one member of the cast to the next, and
/// the period of the light running along them afterwards.
pub const GET_STARTED_TRAIL: f32 = 0.4;
pub const GET_STARTED_TRAIL_FLOW: f32 = 1.4;
pub const GET_STARTED_LEAVE_AT: f32 = 3.9;
pub const GET_STARTED_LEAVE: f32 = 0.55;
/// The stage giving way to the canvas, and the emote's flight to the top.
pub const GET_STARTED_LIFT: f32 = 0.7;
pub const GET_STARTED_FLIGHT: f32 = 0.75;
pub const GET_STARTED_CARDS_AT: f32 = 4.35;
pub const GET_STARTED_CARD_STAGGER: f32 = 0.12;
pub const GET_STARTED_CARD_GROW: f32 = 0.5;
/// Content resolving from blur (title, a card's content, Continue).
pub const GET_STARTED_REVEAL: f32 = 0.5;
pub const GET_STARTED_CLOSE: f32 = 0.32;
/// The whole opening: Continue (after the title and four cards) resolved.
pub const GET_STARTED_OPEN: f32 =
    GET_STARTED_CARDS_AT + GET_STARTED_CARD_STAGGER * 5.0 + GET_STARTED_CARD_GROW + GET_STARTED_REVEAL;
/// Hover and press feedback.
pub const HOVER: f32 = 0.12;
/// How long the pointer rests on a shortened label before its tooltip
/// fades in (over `HOVER`).
pub const TOOLTIP_DELAY: f64 = 0.5;
/// Silence that ends a voice conversation the wake word started: the
/// microphone goes back to waiting for the word.
pub const WAKE_IDLE: f64 = 20.0;
/// How long left ⌘ is held alone before it counts as talking (shorter is
/// a shortcut on its way).
pub const PUSH_TO_TALK_HOLD: f64 = 0.35;
/// Memory explorer: grows out of the Memory node and back.
pub const MEMORY_OPEN: f32 = 0.46;
pub const MEMORY_CLOSE: f32 = 0.3;
/// How long freshly learned memories pulse, and one pulse's period.
pub const MEMORY_LEARNED: f64 = 6.0;
pub const MEMORY_PULSE: f32 = 1.2;
/// Maximum blur for materialising content (logical px).
pub const BLUR: f32 = 4.0;
/// Frame interval while the window is in the background (focused windows
/// render every display refresh).
pub const IDLE_FRAME: f64 = 1.0 / 8.0;
/// The timeline's selected dot travelling to another session, and its
/// trail fading once it arrives.
pub const TIMELINE_TRAVEL: f32 = 0.38;
pub const TIMELINE_TRAIL: f32 = 0.5;
/// One pulse of a session running in the background.
pub const TIMELINE_PULSE: f32 = 1.6;
/// Shortest time between two trackpad pulses (s), so fast drags never buzz.
pub const HAPTIC_GAP: f64 = 0.05;
/// Time between the strikes of one firmer trackpad pulse (s).
pub const HAPTIC_BURST: f64 = 0.02;

pub const ENTER: Easing = Easing::OUT;
pub const MORPH_EASE: Easing = Easing::IN_OUT;
/// After a swipe through a page's history (s): the momentum that follows
/// takes no second step.
pub const PAGE_SWIPE_REST: f64 = 0.6;
/// The browser card growing over the window, and shrinking back.
pub const BROWSER_EXPAND: f32 = 0.42;
pub const BROWSER_COLLAPSE: f32 = 0.3;
/// Turns per second of a loading spinner.
pub const SPINNER_TURNS: f32 = 1.1;
/// A browser page's old frame fading out over the one that replaced it
/// at another size (s).
pub const PAGE_CROSSFADE: f32 = 0.22;
/// A status button changing stage (at rest, busy, done): its width eases
/// to the new content while the old blurs out and the new blurs in.
pub const STATUS_MORPH: f32 = 0.35;
/// A done check drawing its stroke, after a short delay (transitions.dev's
/// success check).
pub const SUCCESS_CHECK: f32 = 0.5;
/// How long a status button stays done, long enough to read, before it
/// eases back to rest (s; transitions.dev's revert hold).
pub const STATUS_DONE_HOLD: f32 = 3.0;
/// A done status button easing back to rest (transitions.dev's revert).
pub const STATUS_REVERT: f32 = 0.28;
pub const SUCCESS_DRAW_DELAY: f32 = 0.08;
/// The update screen: one sweep of light across "Updating Superfik", and
/// one pass of an indeterminate bar's segment (s).
pub const UPDATE_SHIMMER: f32 = 2.2;
pub const UPDATE_BAR_PASS: f32 = 1.4;
