use gbase::{render, winit::dpi::Size, Context};
use gbase_utils::image::imageops::colorops::contrast_in_place;

use crate::{
    ui_font::TextMeasurer,
    ui_layout::{
        Alignment, Axis, ContentType, LayoutDirection, Sizing, TextInfo, UIElement, UIElementId,
        ROOT_ELEMENT,
    },
};

pub struct UILayouter {
    elems: Vec<UIElement>,
    element_stack: Vec<usize>,
}

impl UILayouter {
    pub fn new() -> Self {
        let mut layouter = Self {
            elems: Vec::new(),
            element_stack: Vec::new(),
        };
        layouter.reset();
        layouter
    }

    pub fn reset(&mut self) {
        self.elems = vec![UIElement::new()];
        self.element_stack = vec![ROOT_ELEMENT];
    }

    pub fn elements(&self) -> &[UIElement] {
        &self.elems
    }

    pub fn get_element(&self, handle: &UIElementId) -> &UIElement {
        &self.elems[handle.0]
    }

    pub fn add_element<F: FnOnce(&mut UILayouter) -> R, R>(
        &mut self,
        element: UIElement,
        children: F,
    ) -> (UIElementId, R) {
        let element_index = self.open_element(element);
        let children = children(self);
        self.close_element();
        (element_index, children)
    }

    /// Add element to stack and set parent as current top of stack
    fn open_element(&mut self, mut element: UIElement) -> UIElementId {
        // point to parent
        let parent = *self
            .element_stack
            .last()
            .expect("element stack can not be empty");
        element.parent = parent;

        // add element to global state
        self.elems.push(element);

        // add element to parents child list
        let element_index = self.elems.len() - 1;
        self.elems[parent].children.push(element_index);

        self.element_stack.push(element_index);

        UIElementId(element_index)
    }

    fn close_element(&mut self) {
        self.element_stack
            .pop()
            .expect("element stack should never be empty when closing an element");
    }

    /// Layout elements with the screen dimensions as the canvas size
    pub fn layout_elements_fullscreen(
        &mut self,
        ctx: &mut Context,
        text_measurer: &mut impl TextMeasurer,
    ) {
        let screen_size = render::surface_size(ctx);
        self.layout_elements(
            text_measurer,
            screen_size.width as f32,
            screen_size.height as f32,
        )
    }

    pub fn layout_elements(
        &mut self,
        text_measurer: &mut impl TextMeasurer,
        root_width: f32,
        root_height: f32,
    ) {
        self.elems[ROOT_ELEMENT].size[0] = root_width;
        self.elems[ROOT_ELEMENT].size[1] = root_height;

        #[cfg(debug_assertions)]
        for elem in 1..self.elems.len() {
            let element = &self.elems[elem];

            if !matches!(element.content_type, ContentType::Text) {
                assert!(element.text.is_empty());
            }
        }

        self.intrinsic_pass(Axis::X, text_measurer);

        self.constraint_pass(Axis::X);

        self.fixed_fit_pass(Axis::X);

        self.percent_grow_shrink_pass(Axis::X);

        self.intrinsic_pass(Axis::Y, text_measurer);

        self.constraint_pass(Axis::Y);

        self.fixed_fit_pass(Axis::Y);

        self.percent_grow_shrink_pass(Axis::Y);

        self.position_pass();
    }

    // Sets the intrinsic size, the size the content naturally wants regardless of sizing mode
    //
    /// Children need to be ready before parent due to children content mode so do REVERSE DFS
    fn intrinsic_pass(&mut self, axis: Axis, text_measurer: &mut impl TextMeasurer) {
        let i = match axis {
            Axis::X => 0,
            Axis::Y => 1,
        };

        for elem in (1..self.elems.len()).rev() {
            let element = &self.elems[elem];

            // 1. Calculate intrinsic sizing
            let (content_intrinsic_min, content_intrinsic_max) = match element.content_type {
                ContentType::Text => {
                    let text_info = TextInfo {
                        text: element.text.clone(),
                        text_color: element.text_color,
                        font_size: element.font_size,
                    };
                    match axis {
                        Axis::X => {
                            let layout_result = text_measurer.calculate_preferred_text_size(
                                &text_info.text,
                                text_info.font_size,
                                false,
                            );

                            let intrinsic_min = layout_result.min_width;
                            let intrinsic_max = layout_result.max_width;

                            (intrinsic_min, intrinsic_max)
                        }
                        Axis::Y => {
                            let content_width = element.content_size(Axis::X);

                            let layout_result = text_measurer.layout_text(
                                &text_info.text,
                                text_info.font_size,
                                content_width,
                            );

                            let intrinsic_min = layout_result.height;
                            let intrinsic_max = layout_result.height;

                            self.elems[elem].text_layout = layout_result;

                            (intrinsic_min, intrinsic_max)
                        }
                    }
                }
                ContentType::Children => {
                    let element = &self.elems[elem];
                    let mut intrinsic_min = 0.0;
                    let mut intrinsic_max = 0.0;

                    let layout_dir_matches_axis = match axis {
                        Axis::X => {
                            matches!(element.layout_direction, LayoutDirection::LeftToRight)
                        }
                        Axis::Y => {
                            matches!(element.layout_direction, LayoutDirection::TopToBottom)
                        }
                    };
                    if layout_dir_matches_axis {
                        // accumulate children sizes
                        for &child_index in element.children.iter() {
                            let child = &self.elems[child_index];
                            intrinsic_min += child.intrinsic_min[i];
                            intrinsic_max += child.intrinsic_max[i];
                        }
                        // add gap
                        let child_count = element.children.len().saturating_sub(1);
                        let total_child_gap = child_count as f32 * element.child_gap;
                        intrinsic_min += total_child_gap;
                        intrinsic_max += total_child_gap;
                    } else {
                        // get max size of children
                        for &child_index in element.children.iter() {
                            let child = &self.elems[child_index];
                            // TODO: unsure about this one
                            intrinsic_min = intrinsic_min.max(child.intrinsic_min[i]);
                            intrinsic_max = intrinsic_max.max(child.intrinsic_max[i]);
                        }
                    }

                    (intrinsic_min, intrinsic_max)
                }
            };

            // padding applies regardless of content type
            let padding = self.elems[elem].padding.axis_sum(axis);

            self.elems[elem].intrinsic_min[i] = content_intrinsic_min + padding;
            self.elems[elem].intrinsic_max[i] = content_intrinsic_max + padding;
        }
    }

    /// Sets the constraint size by using the intrinsic size, sizing mode and override min/max
    ///
    /// Children need to be ready before parent due to fit sizing mode so do REVERSE DFS
    fn constraint_pass(&mut self, axis: Axis) {
        let i = match axis {
            Axis::X => 0,
            Axis::Y => 1,
        };

        for elem in (1..self.elems.len()).rev() {
            let element = &self.elems[elem];
            let padding = element.padding.axis_sum(axis);

            let (sizing_min, sizing_max) = match element.sizing[i] {
                Sizing::Fit => {
                    match element.content_type {
                        // already calculated in intrinsic pass
                        ContentType::Text => (element.intrinsic_min[i], element.intrinsic_max[i]),
                        // needs to be recalculated since chilren might have changed size
                        // TODO: is it neccessary?
                        ContentType::Children => {
                            let mut children_min = 0.0;
                            let mut children_max = 0.0;

                            let layout_dir_matches_axis = match axis {
                                Axis::X => {
                                    matches!(element.layout_direction, LayoutDirection::LeftToRight)
                                }
                                Axis::Y => {
                                    matches!(element.layout_direction, LayoutDirection::TopToBottom)
                                }
                            };

                            if layout_dir_matches_axis {
                                // accumulate children sizes
                                for &child_index in element.children.iter() {
                                    let child = &self.elems[child_index];
                                    children_min += child.min[i];

                                    // ignore grow and percent since their sizes are not set yet
                                    // TODO: might be cases where this breaks?
                                    if !matches!(child.sizing[i], Sizing::Grow | Sizing::Percent(_))
                                    {
                                        children_max += child.max[i];
                                    }
                                }
                                // add gap
                                let child_count = element.children.len().saturating_sub(1);
                                let total_child_gap = child_count as f32 * element.child_gap;
                                children_min += total_child_gap;
                                children_max += total_child_gap;
                            } else {
                                // get max size of children
                                for &child_index in element.children.iter() {
                                    let child = &self.elems[child_index];
                                    // TODO: unsure about this one
                                    children_min = children_min.max(child.min[i]);

                                    // ignore grow and percent since their sizes are not set yet
                                    // TODO: might be cases where this breaks?
                                    if !matches!(child.sizing[i], Sizing::Grow | Sizing::Percent(_))
                                    {
                                        children_max = children_max.max(child.max[i]);
                                    }
                                }
                            }
                            (children_min + padding, children_max + padding)
                        }
                    }
                }
                Sizing::Fixed(fixed_size) => {
                    // TODO: correct?
                    // ignore intrinsic size and padding
                    (fixed_size, fixed_size)
                }
                Sizing::Grow => (0.0 + padding, f32::MAX + padding),
                Sizing::Percent(_) => (0.0 + padding, f32::MAX + padding),
            };

            // Sizing mode based sizing
            let element = &self.elems[elem];

            let override_min = element.min_override[i];
            let override_max = element.max_override[i];

            let min = sizing_min.clamp(override_min, override_max);
            let max = sizing_max.clamp(override_min, override_max);

            self.elems[elem].min[i] = min;
            self.elems[elem].max[i] = max;
        }
    }

    /// Set the size of elements using fixed and fit sizing mode
    ///
    /// Only uses calculated constraints so iteration order doesnt matter, therefore do normal DFS
    fn fixed_fit_pass(&mut self, axis: Axis) {
        let i = match axis {
            Axis::X => 0,
            Axis::Y => 1,
        };

        for elem in 1..self.elems.len() {
            let element = &self.elems[elem];
            match element.sizing[i] {
                Sizing::Fixed(fixed_size) => {
                    self.elems[elem].size[i] = fixed_size.clamp(element.min[i], element.max[i]);
                }
                Sizing::Fit => {
                    // fit assumed to be max-content
                    self.elems[elem].size[i] = element.max[i].clamp(element.min[i], element.max[i]);
                }
                _ => (),
            }
        }
    }

    /// Sets percent sizing, then grows or shrinks elements as needed
    /// Only Sizing::Grow are allowed to grow
    /// All elements with size > min_size are allowed to shrink
    ///
    /// Iterates DFS so parent is always processed before child
    /// When iterating an element will loop through its children and grow those with Grow sizing
    /// The percent does however need to be applied first so the grow knows how much space is left
    /// but percent can not be its own pass since it depends on parents with Grow
    fn percent_grow_shrink_pass(&mut self, axis: Axis) {
        let i = match axis {
            Axis::X => 0,
            Axis::Y => 1,
        };

        for elem in 0..self.elems.len() {
            let element = self.elems[elem].clone();

            let content_size = element.content_size(axis);

            // percent on all children
            for &child in element.children.iter() {
                if let Sizing::Percent(p) = self.elems[child].sizing[i] {
                    let child_size = content_size * p;

                    let min = self.elems[child].min[i];
                    let max = self.elems[child].max[i];
                    self.elems[child].size[i] = child_size.clamp(min, max);
                }
            }

            let layout_dir_matches_axis = match axis {
                Axis::X => matches!(element.layout_direction, LayoutDirection::LeftToRight),
                Axis::Y => matches!(element.layout_direction, LayoutDirection::TopToBottom),
            };

            // grow/shrink
            if layout_dir_matches_axis {
                let mut remaining_size = content_size;

                // remove gaps
                remaining_size -=
                    (element.children.len().saturating_sub(1)) as f32 * element.child_gap;

                // remove child sizes
                for &child in element.children.iter() {
                    remaining_size -= self.elems[child].size[i];
                }

                // grow children
                if remaining_size > 0.0 {
                    let mut growable = Vec::new();
                    for &child in element.children.iter() {
                        if let Sizing::Grow = self.elems[child].sizing[i] {
                            growable.push(child)
                        }
                    }
                    // distribute remaining size
                    while remaining_size > 0.0 && !growable.is_empty() {
                        // find smallest and second smallest elements sizes smallest and
                        // seconds smallest doesnt have to be a single element each
                        let mut smallest = f32::MAX;
                        let mut second_smallest = f32::MAX;
                        let mut smallest_count = 0;
                        for &child in growable.iter() {
                            let child_size = self.elems[child].size[i];
                            if child_size < smallest {
                                second_smallest = smallest;
                                smallest = child_size;
                                smallest_count = 1;
                            } else if child_size == smallest {
                                smallest_count += 1;
                            } else if child_size < second_smallest {
                                second_smallest = child_size;
                            }
                        }

                        // if there are multiple with the smallest size and there is not enough
                        // to add to all of them, then distribute the remaining size
                        let size_to_make_equal = second_smallest - smallest;
                        let available_size_after_sharing = remaining_size / smallest_count as f32;
                        let size_to_add = size_to_make_equal.min(available_size_after_sharing);

                        // add size to smallest elements
                        // remove element if reached its max size
                        growable.retain(|&child_index| {
                            let child = &self.elems[child_index];

                            if child.size[i] != smallest {
                                return true;
                            }

                            let old_size = child.size[i];
                            let new_size =
                                (old_size + size_to_add).clamp(child.min[i], child.max[i]);

                            self.elems[child_index].size[i] = new_size;
                            remaining_size -= new_size - old_size;

                            new_size < self.elems[child_index].max[i]
                        });
                    }
                }

                // shrink children
                // NOTE: must be called after grow calculations above since grow can cause remaining
                // size to become negative due to min size constraints, so cant put this behind else branch
                if remaining_size < 0.0 {
                    let mut shrinkable = Vec::<usize>::new();
                    for &child in element.children.iter() {
                        match self.elems[child].sizing[i] {
                            Sizing::Grow => shrinkable.push(child), // TODO: is this needed, shouldnt be able to grow if there is too little space
                            Sizing::Fit => shrinkable.push(child),
                            _ => (), // TODO: eventually add all that have min_size < size
                        }
                    }
                    // shrink to fit overflowing size
                    while remaining_size < 0.0 && !shrinkable.is_empty() {
                        let mut largest = f32::MIN;
                        let mut second_largest = f32::MIN;
                        let mut largest_count = 0;

                        for &child in shrinkable.iter() {
                            let child_size = self.elems[child].size[i];
                            if child_size > largest {
                                second_largest = largest;
                                largest = child_size;
                                largest_count = 1;
                            } else if child_size == largest {
                                largest_count += 1;
                            } else if child_size > second_largest {
                                second_largest = child_size;
                            }
                        }

                        // if there are multiple with the largest size and there is not enough
                        // to add to all of them, then distribute the remaining size
                        let size_to_make_equal = second_largest - largest; // negative
                        let available_size_after_sharing = remaining_size / largest_count as f32; // negative
                        let size_to_add = size_to_make_equal.max(available_size_after_sharing); // negative

                        shrinkable.retain(|&child_index| {
                            let child = &self.elems[child_index];

                            if child.size[i] != largest {
                                return true;
                            }

                            let old_size = child.size[i];
                            let new_size =
                                (old_size + size_to_add).clamp(child.min[i], child.max[i]);

                            self.elems[child_index].size[i] = new_size;
                            remaining_size -= new_size - old_size;

                            new_size > self.elems[child_index].min[i]
                        });
                    }
                }
            // off axis
            } else {
                // on cross axis no shrinking can occur only Grow elements will be affected
                // here, all other elements already have set sizes from previous passes
                for &child_index in element.children.iter() {
                    let child = &self.elems[child_index];

                    if let Sizing::Grow = child.sizing[i] {
                        let new_size = content_size.clamp(child.min[i], child.max[i]);
                        self.elems[child_index].size[i] = new_size;
                    }
                }
            }
        }
    }

    /// Positions elements relative to their parent element on both x and y axis
    ///
    /// Iterates DFS so parent is always processed before child
    fn position_pass(&mut self) {
        // TODO: could this by using parent pointer instead?
        for elem in 1..self.elems.len() {
            let element = &self.elems[elem];

            let x = element.pos[0] + element.padding.left;
            let y = element.pos[1] + element.padding.top;

            let child_gap = element.child_gap;

            match element.layout_direction {
                LayoutDirection::LeftToRight => {
                    // calculate remaingin size by removing child gap and children sizes
                    let mut remaining_size = element.content_size(Axis::X);
                    remaining_size -=
                        (element.children.len().saturating_sub(1)) as f32 * element.child_gap;
                    for &child in element.children.iter() {
                        remaining_size -= self.elems[child].size[0];
                    }

                    let mut main_axis_offset = match element.alignment[0] {
                        Alignment::Start => 0.0,
                        Alignment::Center => remaining_size / 2.0,
                        Alignment::End => remaining_size,
                    };

                    // calculate positions
                    for child_index in element.children.clone().into_iter() {
                        // cross axis alignment needs to be calculated per element
                        let remaining_size = self.elems[elem].content_size(Axis::Y)
                            - self.elems[child_index].size[1];

                        let cross_axis_offset = match self.elems[elem].alignment[1] {
                            Alignment::Start => 0.0,
                            Alignment::Center => remaining_size / 2.0,
                            Alignment::End => remaining_size,
                        };

                        self.elems[child_index].pos[0] = x + main_axis_offset;
                        self.elems[child_index].pos[1] = y + cross_axis_offset;

                        main_axis_offset += self.elems[child_index].size[0] + child_gap;
                    }
                }
                LayoutDirection::TopToBottom => {
                    let mut remaining_size = element.content_size(Axis::Y);
                    remaining_size -=
                        (element.children.len().saturating_sub(1)) as f32 * element.child_gap;
                    for &child in element.children.iter() {
                        remaining_size -= self.elems[child].size[1];
                    }

                    let mut main_axis_offset = match element.alignment[1] {
                        Alignment::Start => 0.0,
                        Alignment::Center => remaining_size / 2.0,
                        Alignment::End => remaining_size,
                    };

                    for child_index in element.children.clone().into_iter() {
                        // cross axis alignment needs to be calculated per element
                        let remaining_size = self.elems[elem].content_size(Axis::X)
                            - self.elems[child_index].size[0];

                        let cross_axis_offset = match self.elems[elem].alignment[0] {
                            Alignment::Start => 0.0,
                            Alignment::Center => remaining_size / 2.0,
                            Alignment::End => remaining_size,
                        };

                        self.elems[child_index].pos[0] = x + cross_axis_offset;
                        self.elems[child_index].pos[1] = y + main_axis_offset;
                        main_axis_offset += self.elems[child_index].size[1] + child_gap;
                    }
                }
            }
        }
    }
}
