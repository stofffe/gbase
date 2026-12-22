pub mod builder;
pub mod layouter;

#[cfg(test)]
mod test;

use std::{f32, fmt::Display};

use gbase::egui::ahash::HashSet;

use crate::ui_layout::layouter::UILayouter;

const ROOT_ELEMENT: usize = 0;

#[derive(Debug, Clone)]
pub struct UIElement {
    // interaction
    pub local_id: Option<UIElementId>,
    parent_scoped_id: Option<UIElementId>,
    consume_hot: bool,
    consume_active: bool,
    override_hover: Option<bool>,
    override_active: Option<bool>,
    // inherit hot/active?

    // general
    content_type: ContentType,
    sizing: [Sizing; 2],
    alignment: [Alignment; 2],
    padding: Padding,
    pub background_color: [f32; 4],
    pub hover_background_color: Option<[f32; 4]>,
    pub active_background_color: Option<[f32; 4]>,
    min_override: [f32; 2],
    max_override: [f32; 2],
    pub border_radius: BorderRadius, // could add per corner later
    hover_animation_duration: f32,   // in s
    active_animation_duration: f32,  // in s

    // container
    layout_direction: LayoutDirection,
    child_gap: f32,

    // text
    pub text: String,
    pub text_color: [f32; 4],
    pub font_size: u32,

    // calculated
    pub text_layout: TextLayoutResult,
    intrinsic_min: [f32; 2],
    intrinsic_max: [f32; 2],
    min: [f32; 2],
    max: [f32; 2],
    pub size: [f32; 2],
    pub pos: [f32; 2],
    pub parent: usize,
    pub children: Vec<usize>,
}

impl UIElement {
    pub fn new() -> Self {
        Self {
            // interaction
            local_id: None,
            parent_scoped_id: None,
            consume_hot: true,
            consume_active: true,
            override_hover: None,
            override_active: None,

            // general
            content_type: ContentType::Children,
            sizing: [Sizing::Fit, Sizing::Fit],
            alignment: [Alignment::Start, Alignment::Start],
            padding: Padding {
                top: 0.0,
                bottom: 0.0,
                left: 0.0,
                right: 0.0,
            },
            background_color: [0.0, 0.0, 0.0, 1.0],
            hover_background_color: None,
            active_background_color: None,
            min_override: [0.0, 0.0],
            max_override: [f32::MAX, f32::MAX],
            border_radius: BorderRadius {
                top_left: 0.0,
                top_right: 0.0,
                bottom_left: 0.0,
                bottom_right: 0.0,
            },
            hover_animation_duration: 0.0,
            active_animation_duration: 0.0,

            // container
            layout_direction: LayoutDirection::LeftToRight,
            child_gap: 0.0,

            // text
            text: String::new(),
            text_color: [0.0, 0.0, 0.0, 1.0],
            font_size: 12,

            // calculated
            text_layout: TextLayoutResult {
                width: 0.0,
                height: 0.0,
                glyphs: Vec::new(),
            },
            intrinsic_min: [0.0, 0.0],
            intrinsic_max: [0.0, 0.0],
            min: [0.0, 0.0],
            max: [0.0, 0.0],
            size: [0.0, 0.0],
            pos: [0.0, 0.0],
            parent: ROOT_ELEMENT,
            children: Vec::new(),
        }
    }

    //
    // Draw
    //

    pub fn build_with_children<R>(
        self,
        layouter: &mut UILayouter,
        children: impl FnOnce(&mut UILayouter) -> R,
    ) -> UIElementBuildResult<R> {
        layouter.add_element(self, children)
    }

    pub fn build(self, layouter: &mut UILayouter) -> UIElementBuildResult<()> {
        layouter.add_element(self, |_| {})
    }

    //
    // Helpers
    //

    pub fn content_size(&self, axis: Axis) -> f32 {
        let content_size = match axis {
            Axis::X => self.size[0] - self.padding.horizontal_sum(),
            Axis::Y => self.size[1] - self.padding.vertical_sum(),
        };
        // TODO: could just max(0.0) above but wanna see if this ever happens
        debug_assert!(content_size >= 0.0);
        content_size
    }

    pub fn content_pos(&self, axis: Axis) -> f32 {
        match axis {
            Axis::X => self.pos[0] + self.padding.left,
            Axis::Y => self.pos[1] + self.padding.top,
        }
    }

    pub fn scoped_id(&self) -> Option<UIElementId> {
        let Some(parent_id) = self.parent_scoped_id.as_ref() else {
            return self.local_id.clone();
        };

        self.local_id
            .as_ref()
            .map(|local_id| parent_id.extend(local_id.clone()))
    }
}

// TODO: should probably be a u64/u128 that hashes each step of the way
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UIElementId(String);

impl Display for UIElementId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl UIElementId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn extend(&self, id: impl Into<UIElementId>) -> UIElementId {
        UIElementId::new(format!("{}->{}", self.0, id.into().0))
    }
}

impl<T: Into<String>> From<T> for UIElementId {
    fn from(value: T) -> Self {
        UIElementId::new(value)
    }
}

impl AsRef<UIElementId> for UIElementId {
    fn as_ref(&self) -> &UIElementId {
        self
    }
}

#[derive(Debug, Clone)]
pub enum PointerButton {
    Primary,
    Secondary,
}

#[derive(Debug, Clone)]
pub enum UIInputEvent {
    PointerMoved { position: [f32; 2] },
    PointerPressed { button: PointerButton },
    PointerReleased { button: PointerButton },
}

#[derive(Debug, Clone)]
pub struct UIInput {
    // TODO: handle mouse not on screen
    dt: f32, // in s

    events: Vec<UIInputEvent>,
}

impl UIInput {
    pub const fn new(dt: f32, events: Vec<UIInputEvent>) -> Self {
        Self { dt, events }
    }
}

pub struct UIInputState {
    delta_time: f32,

    pointer_pos: [f32; 2],

    // TODO: use double hashsets
    pointer_pressed: bool,
    pointer_down: bool,
    pointer_released: bool,
}

#[derive(Clone)]
pub struct Interaction {
    pub clicked: bool,
    pub hovered: bool,
    pub active: bool,
    pub focused: bool,
    /// In pixels, can be negative
    pub mouse_pos_relative: [f32; 2],
    /// [0,1] clamped between edges
    pub mouse_pos_relative_normalized: [f32; 2],

    pub hover_transition: f32,  // [0,1]
    pub active_transition: f32, // [0,1]
}

#[derive(Debug, Clone)]
pub struct InteractionState {
    /// Used for pruning old values
    frame_index: u64,

    pub hover_transition: f32,  // [0,1]
    pub active_transition: f32, // [0,1]

    pub active: bool,
}

#[derive(Clone)]
pub struct UIElementBuildResult<R> {
    pub id: Option<UIElementId>,
    pub interaction: Option<Interaction>,
    pub result: R,
}

#[derive(Clone, Copy)]
pub enum Axis {
    X,
    Y,
}

#[derive(Debug, Clone)]
pub struct ContainerInfo {
    layout_direction: LayoutDirection,
    child_gap: f32,
}

impl ContainerInfo {
    pub fn new() -> Self {
        Self {
            layout_direction: LayoutDirection::LeftToRight,
            child_gap: 0.0,
        }
    }

    pub fn direction(mut self, direction: LayoutDirection) -> Self {
        self.layout_direction = direction;
        self
    }

    pub fn child_gap(mut self, child_gap: f32) -> Self {
        self.child_gap = child_gap;
        self
    }
}

#[derive(Debug, Clone)]
pub enum ContentType {
    Children,
    Text,
}

#[derive(Debug, Clone)]
pub struct TextInfo {
    pub text: String,
    pub text_color: [f32; 4],
    pub font_size: u32,
}

#[derive(Debug, Clone)]
pub enum Sizing {
    Fixed(f32),
    Fit, // acts as fit(max_content) right now
    Percent(f32),
    Grow,
}

#[derive(Debug, Clone)]
pub enum LayoutDirection {
    LeftToRight,
    TopToBottom,
}

#[derive(Debug, Clone)]
pub enum Alignment {
    Start,
    Center,
    End,
}

#[derive(Debug, Clone, Copy)]
pub struct BorderRadius {
    pub top_left: f32,
    pub top_right: f32,
    pub bottom_left: f32,
    pub bottom_right: f32,
}

impl BorderRadius {
    pub fn new(top_left: f32, top_right: f32, bottom_left: f32, bottom_right: f32) -> Self {
        Self {
            top_left,
            top_right,
            bottom_left,
            bottom_right,
        }
    }

    pub fn all(radius: f32) -> Self {
        Self {
            top_left: radius,
            top_right: radius,
            bottom_left: radius,
            bottom_right: radius,
        }
    }
}

impl From<f32> for BorderRadius {
    fn from(val: f32) -> Self {
        BorderRadius::all(val)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Padding {
    top: f32,
    bottom: f32,
    left: f32,
    right: f32,
}

impl Padding {
    pub fn new(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self {
            top,
            bottom,
            left,
            right,
        }
    }

    pub fn all(padding: f32) -> Self {
        Self {
            top: padding,
            bottom: padding,
            left: padding,
            right: padding,
        }
    }

    pub fn symmetric(horizontal: f32, vertical: f32) -> Self {
        Self {
            top: vertical,
            bottom: vertical,
            left: horizontal,
            right: horizontal,
        }
    }

    fn horizontal_sum(&self) -> f32 {
        self.left + self.right
    }
    fn vertical_sum(&self) -> f32 {
        self.bottom + self.top
    }
    fn axis_sum(&self, axis: Axis) -> f32 {
        match axis {
            Axis::X => self.horizontal_sum(),
            Axis::Y => self.vertical_sum(),
        }
    }
}

impl From<f32> for Padding {
    fn from(value: f32) -> Self {
        Padding::all(value)
    }
}

#[derive(Debug)]
pub struct TextSizeResult {
    pub min_width: f32,
    pub min_height: f32,
    pub max_width: f32,
    pub max_height: f32,
}

// TODO: should not be clone
#[derive(Debug, Clone)]
pub struct TextLayoutResult {
    pub width: f32,
    pub height: f32,

    pub glyphs: Vec<Glyph>,
}

// glyph relative to its parent container

#[derive(Debug, Clone)]
pub struct Glyph {
    pub character: char,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl UIElement {
    pub fn with_id(mut self, id: impl Into<UIElementId>) -> Self {
        self.local_id = Some(id.into());
        self
    }

    pub fn with_consume_hot(mut self, consume_hot: bool) -> Self {
        self.consume_hot = consume_hot;
        self
    }

    pub fn with_consume_active(mut self, consume_active: bool) -> Self {
        self.consume_active = consume_active;
        self
    }

    pub fn with_override_hot(mut self, override_hot: bool) -> Self {
        self.override_hover = Some(override_hot);
        self
    }

    pub fn with_override_active(mut self, override_active: bool) -> Self {
        self.override_active = Some(override_active);
        self
    }

    //
    // Attributes
    //

    pub fn with_sizing_x(mut self, sizing: Sizing) -> Self {
        self.sizing[0] = sizing;
        self
    }

    pub fn with_sizing_y(mut self, sizing: Sizing) -> Self {
        self.sizing[1] = sizing;
        self
    }

    pub fn with_alignment_x(mut self, alignment: Alignment) -> Self {
        self.alignment[0] = alignment;
        self
    }

    pub fn with_alignment_y(mut self, alignment: Alignment) -> Self {
        self.alignment[1] = alignment;
        self
    }

    pub fn with_max_x(mut self, size: f32) -> Self {
        self.max_override[0] = size;
        self
    }

    pub fn with_max_y(mut self, size: f32) -> Self {
        self.max_override[1] = size;
        self
    }

    pub fn with_min_x(mut self, size: f32) -> Self {
        self.min_override[0] = size;
        self
    }

    pub fn with_min_y(mut self, size: f32) -> Self {
        self.min_override[1] = size;
        self
    }

    pub fn with_color(mut self, background_color: impl Into<[f32; 4]>) -> Self {
        self.background_color = background_color.into();
        self
    }

    pub fn with_hover_color(mut self, hover_background_color: impl Into<[f32; 4]>) -> Self {
        self.hover_background_color = Some(hover_background_color.into());
        self
    }

    pub fn with_active_color(mut self, active_background_color: impl Into<[f32; 4]>) -> Self {
        self.active_background_color = Some(active_background_color.into());
        self
    }

    pub fn with_layout_direction(mut self, layout_direction: LayoutDirection) -> Self {
        self.layout_direction = layout_direction;
        self
    }

    pub fn with_padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    pub fn with_child_gap(mut self, child_gap: f32) -> Self {
        self.child_gap = child_gap;
        self
    }

    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self.content_type = ContentType::Text;
        self
    }

    pub fn with_font_size(mut self, font_size: u32) -> Self {
        self.font_size = font_size;
        self
    }

    pub fn with_text_color(mut self, text_color: impl Into<[f32; 4]>) -> Self {
        self.text_color = text_color.into();
        self
    }

    pub fn with_border_radius(mut self, border_radius: impl Into<BorderRadius>) -> Self {
        self.border_radius = border_radius.into();
        self
    }

    pub fn with_hover_animation_duration(mut self, hover_animation_duration: f32) -> Self {
        self.hover_animation_duration = hover_animation_duration;
        self
    }

    pub fn with_active_animation_duration(mut self, active_animation_duration: f32) -> Self {
        self.active_animation_duration = active_animation_duration;
        self
    }
}
