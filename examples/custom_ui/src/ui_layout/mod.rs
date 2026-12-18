pub mod builder;
pub mod layouter;

#[cfg(test)]
mod test;

use std::{f32, fmt::Display};

use crate::ui_layout::layouter::UILayouter;
use gbase::glam::{vec4, Vec4};

const ROOT_ELEMENT: usize = 0;
const DEFAULT_INTERACTION_ID: &str = "DEFAULT_INTERACTION_ID";

#[derive(Debug, Clone)]
pub struct UIElement {
    // interaction
    id: UIElementId,
    ignore_in_input: bool,

    // general
    content_type: ContentType,
    sizing: [Sizing; 2],
    alignment: [Alignment; 2],
    padding: Padding,
    pub background_color: Vec4,
    min_override: [f32; 2],
    max_override: [f32; 2],
    pub border_radius: BorderRadius, // could add per corner later

    // container
    layout_direction: LayoutDirection,
    child_gap: f32,

    // text
    pub text: String,
    pub text_color: Vec4,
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
            id: UIElementId::new(DEFAULT_INTERACTION_ID),
            ignore_in_input: false,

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
            background_color: vec4(0.0, 0.0, 0.0, 1.0),
            min_override: [0.0, 0.0],
            max_override: [f32::MAX, f32::MAX],
            border_radius: BorderRadius {
                top_left: 0.0,
                top_right: 0.0,
                bottom_left: 0.0,
                bottom_right: 0.0,
            },

            // container
            layout_direction: LayoutDirection::LeftToRight,
            child_gap: 0.0,

            // text
            text: String::new(),
            text_color: vec4(0.0, 0.0, 0.0, 1.0),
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
        children: impl FnOnce(&mut UILayouter, &Interaction) -> R,
    ) -> UIElementBuildResult<R> {
        layouter.add_element(self, children)
    }

    pub fn build(self, layouter: &mut UILayouter) -> UIElementBuildResult<()> {
        layouter.add_element(self, |_, _| {})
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
}

#[derive(Debug, Clone, PartialEq, Eq)]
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

    pub fn none() -> Self {
        Self(DEFAULT_INTERACTION_ID.into())
    }
}

impl<T: Into<String>> From<T> for UIElementId {
    fn from(value: T) -> Self {
        UIElementId::new(value)
    }
}

#[derive(Clone)]
pub struct Interaction {
    pub pressed: bool,
    pub hovered: bool,
    pub active: bool,
    /// In pixels, can be negative
    pub mouse_pos_relative: [f32; 2],
    /// [0,1] clamped between edges
    pub mouse_pos_relative_normalized: [f32; 2],
}

#[derive(Clone)]
pub struct UIElementBuildResult<R> {
    pub interaction: Interaction,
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
    pub text_color: Vec4,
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
        self.id = id.into();
        self
    }
    pub fn set_id(&mut self, id: impl Into<UIElementId>) {
        self.id = id.into();
    }

    pub fn with_ignore_in_input(mut self, ignore_in_input: bool) -> Self {
        self.ignore_in_input = ignore_in_input;
        self
    }
    pub fn set_ignore_in_input(&mut self, ignore_in_input: bool) {
        self.ignore_in_input = ignore_in_input;
    }

    //
    // Attributes
    //

    pub fn with_sizing_x(mut self, sizing: Sizing) -> Self {
        self.sizing[0] = sizing;
        self
    }
    pub fn set_sizing_x(&mut self, sizing: Sizing) {
        self.sizing[0] = sizing;
    }

    pub fn with_sizing_y(mut self, sizing: Sizing) -> Self {
        self.sizing[1] = sizing;
        self
    }
    pub fn set_sizing_y(&mut self, sizing: Sizing) {
        self.sizing[1] = sizing;
    }

    pub fn with_alignment_x(mut self, alignment: Alignment) -> Self {
        self.alignment[0] = alignment;
        self
    }
    pub fn set_alignment_x(&mut self, alignment: Alignment) {
        self.alignment[0] = alignment;
    }

    pub fn with_alignment_y(mut self, alignment: Alignment) -> Self {
        self.alignment[1] = alignment;
        self
    }
    pub fn set_alignment_y(&mut self, alignment: Alignment) {
        self.alignment[1] = alignment;
    }

    pub fn with_max_x(mut self, size: f32) -> Self {
        self.max_override[0] = size;
        self
    }
    pub fn set_max_x(&mut self, size: f32) {
        self.max_override[0] = size;
    }

    pub fn with_max_y(mut self, size: f32) -> Self {
        self.max_override[1] = size;
        self
    }
    pub fn set_max_y(&mut self, size: f32) {
        self.max_override[1] = size;
    }

    pub fn with_min_x(mut self, size: f32) -> Self {
        self.min_override[0] = size;
        self
    }
    pub fn set_min_x(&mut self, size: f32) {
        self.min_override[0] = size;
    }

    pub fn with_min_y(mut self, size: f32) -> Self {
        self.min_override[1] = size;
        self
    }
    pub fn set_min_y(&mut self, size: f32) {
        self.min_override[1] = size;
    }

    pub fn with_background_color(mut self, background_color: Vec4) -> Self {
        self.background_color = background_color;
        self
    }
    pub fn set_background_color(&mut self, background_color: Vec4) {
        self.background_color = background_color;
    }

    pub fn with_layout_direction(mut self, layout_direction: LayoutDirection) -> Self {
        self.layout_direction = layout_direction;
        self
    }
    pub fn set_layout_direction(&mut self, layout_direction: LayoutDirection) {
        self.layout_direction = layout_direction;
    }

    pub fn with_padding(mut self, padding: Padding) -> Self {
        self.padding = padding;
        self
    }
    pub fn set_padding(&mut self, padding: Padding) {
        self.padding = padding;
    }

    pub fn with_child_gap(mut self, child_gap: f32) -> Self {
        self.child_gap = child_gap;
        self
    }
    pub fn set_child_gap(&mut self, child_gap: f32) {
        self.child_gap = child_gap;
    }

    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self.content_type = ContentType::Text;
        self
    }
    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = text.into();
        self.content_type = ContentType::Text;
    }

    pub fn with_font_size(mut self, font_size: u32) -> Self {
        self.font_size = font_size;
        self
    }
    pub fn set_font_size(&mut self, font_size: u32) {
        self.font_size = font_size;
    }

    pub fn with_text_color(mut self, text_color: Vec4) -> Self {
        self.text_color = text_color;
        self
    }

    pub fn set_text_color(&mut self, text_color: Vec4) {
        self.text_color = text_color;
    }

    pub fn with_border_radius(mut self, border_radius: BorderRadius) -> Self {
        self.border_radius = border_radius;
        self
    }

    pub fn set_border_radius(&mut self, border_radius: BorderRadius) {
        self.border_radius = border_radius;
    }
}
