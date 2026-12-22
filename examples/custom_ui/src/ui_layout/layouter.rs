use crate::{
    ui_font::TextMeasurer,
    ui_layout::{
        Alignment, Axis, ContentType, Interaction, InteractionState, LayoutDirection,
        PointerButton, Sizing, TextInfo, UIElement, UIElementBuildResult, UIElementId, UIInput,
        UIInputEvent, UIInputState, ROOT_ELEMENT,
    },
    widgets::approach,
};
use gbase::{rustc_hash::FxHashMap, tracing};

pub struct UILayouter {
    // layout
    elems: Vec<UIElement>,
    element_stack: Vec<usize>,

    // input/interaction
    input_state: UIInputState,

    interactions: FxHashMap<UIElementId, Interaction>,
    last_elems: Vec<UIElement>,
    last_interactive_elems: FxHashMap<UIElementId, UIElement>,

    frame_index: u64,
    last_interaction_state: FxHashMap<UIElementId, InteractionState>,

    focused_elem: Option<UIElementId>,
}

impl UILayouter {
    pub fn new() -> Self {
        Self {
            elems: Vec::new(),
            element_stack: Vec::new(),
            last_elems: Vec::new(),
            last_interactive_elems: FxHashMap::default(),
            interactions: FxHashMap::default(),
            input_state: UIInputState {
                delta_time: 0.0,
                pointer_pos: [0.0, 0.0],
                pointer_pressed: false,
                pointer_down: false,
                pointer_released: false,
            },
            last_interaction_state: FxHashMap::default(),
            frame_index: 0,
            focused_elem: None,
        }
    }

    /// Gets the id of element owning the current scope
    pub fn get_current_scope_id(&self) -> Option<UIElementId> {
        let current_index = *self
            .element_stack
            .last()
            .expect("element stack should not be empty when opening an element");

        self.elems[current_index].scoped_id()
    }

    /// Gets the element owning the current scope
    pub fn get_elem_current_scope(&self) -> Option<&UIElement> {
        let id = self.get_current_scope_id()?;

        self.get_elem_absolute(id)
    }

    /// Gets interaction of the element owning the current scope
    pub fn get_interaction_current_scope(&self) -> Option<&Interaction> {
        let id = self.get_current_scope_id()?;

        self.get_interaction_absolute(id)
    }

    /// Get the element relative to the current scope
    pub fn get_elem_relative(&self, id: impl Into<Option<UIElementId>>) -> Option<&UIElement> {
        let id = id.into()?;

        let current_scope_id = self.get_current_scope_id();

        let scoped_id = match current_scope_id {
            None => id,
            Some(scope_id) => scope_id.extend(id),
        };

        self.last_interactive_elems.get(&scoped_id)
    }

    /// Get interaction of the element relative to the current scope
    pub fn get_interaction_relative(
        &self,
        id: impl Into<Option<UIElementId>>,
    ) -> Option<&Interaction> {
        let id = id.into()?;

        let current_scope_id = self.get_current_scope_id();

        let scoped_id = match current_scope_id {
            None => id,
            Some(scope_id) => scope_id.extend(id),
        };

        self.interactions.get(&scoped_id)
    }

    /// Get the element using aboslute scoped path
    pub fn get_elem_absolute(&self, id: impl Into<Option<UIElementId>>) -> Option<&UIElement> {
        let id = id.into()?;

        self.last_interactive_elems.get(&id)
    }

    /// Get the interaction of the element using aboslute scoped path
    pub fn get_interaction_absolute(
        &self,
        id: impl Into<Option<UIElementId>>,
    ) -> Option<&Interaction> {
        let id = id.into()?;

        self.interactions.get(&id)
    }

    pub fn start_frame(
        &mut self,
        width: f32,
        height: f32,
        input: UIInput,
        text_measurer: &mut impl TextMeasurer,
        draw: impl FnOnce(&mut UILayouter),
    ) {
        // setup input
        self.last_elems = self.elems.clone();

        // setup elem lookup
        self.last_interactive_elems.clear();
        for elem in self.last_elems.iter().cloned() {
            if let Some(elem_id) = elem.scoped_id() {
                if self.last_interactive_elems.contains_key(&elem_id) {
                    tracing::error!("element id collision for: {}", elem_id);
                }

                self.last_interactive_elems.insert(elem_id, elem);
            }
        }

        // prune old state
        self.last_interaction_state
            .retain(|_, state| state.frame_index + 1 >= self.frame_index);

        // clear last frames interactions
        self.interactions.clear();

        // transfer input to input state
        self.input_state.delta_time = input.dt;

        self.input_state.pointer_pressed = false;
        self.input_state.pointer_released = false;

        for input_event in input.events {
            match input_event {
                UIInputEvent::PointerMoved { position } => {
                    self.input_state.pointer_pos = position;
                }
                UIInputEvent::PointerPressed { button } => {
                    if let PointerButton::Primary = button {
                        self.input_state.pointer_pressed = true;
                    }
                }
                UIInputEvent::PointerReleased { button } => {
                    if let PointerButton::Primary = button {
                        self.input_state.pointer_released = true;
                    }
                }
            }
        }

        // update pointer down if needed
        if self.input_state.pointer_released {
            self.input_state.pointer_down = false;
        } else if self.input_state.pointer_pressed {
            self.input_state.pointer_down = true;
        }

        let mut hot_consumed = false;
        let mut active_consumed = false;
        let mut focus_consumed = false;

        // iterate reverse bfs to find hot element
        // assumes that later drawn elements are above
        for elem_index in (1..self.last_elems.len()).rev() {
            // how to handle getting this info in add element?
            // already laid out since its from last frame
            let elem = &self.last_elems[elem_index];

            let elem_left = elem.pos[0];
            let elem_right = elem.pos[0] + elem.size[0];
            let elem_top = elem.pos[1];
            let elem_bottom = elem.pos[1] + elem.size[1];

            // could do more advanced sdf border radius testing but we cant control
            // how renderer renders border and its simpler/faster so keep it rectangular
            let mouse_x = self.input_state.pointer_pos[0];
            let mouse_y = self.input_state.pointer_pos[1];
            let mouse_inside = mouse_x >= elem_left
                && mouse_x <= elem_right
                && mouse_y >= elem_top
                && mouse_y <= elem_bottom;

            // set hovered and consume hot
            let hovered = !hot_consumed && mouse_inside;
            if hovered && elem.consume_hot {
                hot_consumed = true;
            }

            // dont do interaction logic for elenents without id
            // EXCEPT for consuming hover which is done above
            let Some(elem_id) = elem.scoped_id() else {
                continue;
            };

            // active
            let just_active = hovered && self.input_state.pointer_pressed;
            let was_active = self
                .last_interaction_state
                .get(&elem_id)
                .map(|state| state.active)
                .unwrap_or(false);

            let active =
                !active_consumed && (just_active || was_active) && self.input_state.pointer_down;
            if active && elem.consume_active {
                active_consumed = true;
            }

            // pressed
            let clicked = hovered && was_active && self.input_state.pointer_released;

            // focused
            if !focus_consumed && clicked {
                self.focused_elem = Some(elem_id.clone());
                focus_consumed = true;
            }

            let focused = self.focused_elem.as_ref() == Some(elem_id.as_ref());

            // mouse pos
            let mouse_pos_relative = [
                self.input_state.pointer_pos[0] - elem.pos[0],
                self.input_state.pointer_pos[1] - elem.pos[1],
            ];
            let mouse_pos_relative_normalized = [
                (mouse_pos_relative[0] / elem.size[0]).clamp(0.0, 1.0),
                (mouse_pos_relative[1] / elem.size[1]).clamp(0.0, 1.0),
            ];

            // apply overrides from user code
            let hovered = elem.override_hover.unwrap_or(hovered);
            let active = elem.override_active.unwrap_or(active);

            // interaction state
            let interaction_state = self
                .last_interaction_state
                .entry(elem_id.clone())
                .or_insert(InteractionState {
                    frame_index: 0,
                    active: false,
                    hover_transition: 0.0,
                    active_transition: 0.0,
                });

            // set fixed values
            interaction_state.frame_index = self.frame_index;
            interaction_state.active = active;

            // hover transition
            let hover_target = if hovered { 1.0 } else { 0.0 };
            let hover_increment = self.input_state.delta_time / elem.hover_animation_duration;
            let hover_transition = approach(
                interaction_state.hover_transition,
                hover_target,
                hover_increment,
            );
            interaction_state.hover_transition = hover_transition;

            // active transition
            let active_target = if active { 1.0 } else { 0.0 };
            let active_increment = self.input_state.delta_time / elem.active_animation_duration;
            let active_transition = approach(
                interaction_state.active_transition,
                active_target,
                active_increment,
            );
            interaction_state.active_transition = active_transition;

            // final interaction return value
            self.interactions.insert(
                elem_id.clone(),
                Interaction {
                    clicked,
                    hovered,
                    active,
                    focused,
                    mouse_pos_relative,
                    mouse_pos_relative_normalized,
                    hover_transition,
                    active_transition,
                },
            );
        }

        // clear focus if needed
        if !focus_consumed && self.input_state.pointer_released {
            self.focused_elem = None;
        }

        // reset state
        let mut root_elem = UIElement::new();
        root_elem.size[0] = width;
        root_elem.size[1] = height;
        self.elems = vec![root_elem];
        self.element_stack = vec![ROOT_ELEMENT];

        // user drawing
        draw(self);

        // layout
        self.layout_elements(text_measurer);

        // increment frame index used for pruning state cache
        self.frame_index += 1;
    }

    pub fn elements(&self) -> &[UIElement] {
        &self.elems
    }

    pub fn add_element<R>(
        &mut self,
        element: UIElement,
        children: impl FnOnce(&mut UILayouter) -> R,
    ) -> UIElementBuildResult<R> {
        //
        // Open element
        //

        let mut elem = element;

        // set parent
        let parent_index = *self
            .element_stack
            .last()
            .expect("element stack should not be empty when opening an element");
        elem.parent = parent_index;

        // set parent scope id
        let parent = &self.elems[parent_index];
        elem.parent_scoped_id = parent.scoped_id();

        // add elem to parents child list
        let element_index = self.elems.len();
        self.elems[parent_index].children.push(element_index);

        // add elem to state
        let elem_id = elem.scoped_id();
        self.elems.push(elem);
        self.element_stack.push(element_index);

        //
        // Handle user callback
        //

        let interaction = elem_id.clone().map(|id| {
            self.interactions.get(&id).cloned().unwrap_or(Interaction {
                clicked: false,
                hovered: false,
                active: false,
                focused: false,
                mouse_pos_relative: [0.0, 0.0],
                mouse_pos_relative_normalized: [0.0, 0.0],
                hover_transition: 0.0,
                active_transition: 0.0,
            })
        });
        let result = children(self);

        //
        // Close element
        //

        self.element_stack
            .pop()
            .expect("element stack should never be empty when closing an element");

        UIElementBuildResult {
            id: elem_id,
            result,
            interaction,
        }
    }

    pub fn layout_elements(&mut self, text_measurer: &mut impl TextMeasurer) {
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

        self.position_pass(Axis::X);

        self.position_pass(Axis::Y);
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

            // Calculate intrinsic sizing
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
    fn position_pass(&mut self, axis: Axis) {
        let i = match axis {
            Axis::X => 0,
            Axis::Y => 1,
        };

        for elem in 0..self.elems.len() {
            let element = &self.elems[elem];

            let mut pos = element.pos[i];
            pos += match axis {
                Axis::X => element.padding.left,
                Axis::Y => element.padding.top,
            };

            let layout_dir_matches_axis = match axis {
                Axis::X => matches!(element.layout_direction, LayoutDirection::LeftToRight),
                Axis::Y => matches!(element.layout_direction, LayoutDirection::TopToBottom),
            };
            if layout_dir_matches_axis {
                let child_gap = element.child_gap;
                let mut remaining_size = element.content_size(axis);
                remaining_size -= (element.children.len().saturating_sub(1)) as f32 * child_gap;
                for &child in element.children.iter() {
                    remaining_size -= self.elems[child].size[i];
                }

                let mut main_axis_offset = match element.alignment[i] {
                    Alignment::Start => 0.0,
                    Alignment::Center => remaining_size / 2.0,
                    Alignment::End => remaining_size,
                };

                for child_index in element.children.clone().into_iter() {
                    self.elems[child_index].pos[i] = pos + main_axis_offset;

                    main_axis_offset += self.elems[child_index].size[i] + child_gap;
                }
            } else {
                for child_index in element.children.clone().into_iter() {
                    // cross axis alignment needs to be calculated per element
                    let remaining_size =
                        self.elems[elem].content_size(axis) - self.elems[child_index].size[i];

                    let cross_axis_offset = match self.elems[elem].alignment[i] {
                        Alignment::Start => 0.0,
                        Alignment::Center => remaining_size / 2.0,
                        Alignment::End => remaining_size,
                    };

                    self.elems[child_index].pos[i] = pos + cross_axis_offset;
                }
            }
        }
    }
}
