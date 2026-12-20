use crate::{
    ui_layout::{
        layouter::UILayouter,
        Sizing::{Fixed, Grow},
        UIElement, UIElementBuildResult, UIElementId,
    },
    BLUE, GREY,
};

pub fn slider_fixed(
    layouter: &mut UILayouter,
    min: f32,
    max: f32,
    value: &mut f32,
) -> UIElementBuildResult<()> {
    slider_advanced(
        layouter,
        min,
        max,
        value,
        UIElement::new()
            .with_sizing_x(Fixed(300.0))
            .with_sizing_y(Fixed(50.0))
            .with_id("slider")
            .with_color(GREY)
            .with_border_radius(5.0),
        UIElement::new()
            .with_sizing_y(Grow)
            .with_sizing_x(Fixed(20.0))
            .with_color(BLUE)
            .with_border_radius(4.0)
            .with_consume_hot(true),
    )
}

pub fn slider_advanced(
    layouter: &mut UILayouter,
    min: f32,
    max: f32,
    value: &mut f32,
    container: UIElement,
    handle: UIElement,
) -> UIElementBuildResult<()> {
    let slider_container_id = container
        .local_id
        .clone()
        .unwrap_or(UIElementId::new("slider"));
    let slider_handle_id = handle
        .local_id
        .clone()
        .unwrap_or(UIElementId::new("handle"));

    let mut normalized_value = (*value - min) / (max - min);
    container
        .with_id(slider_container_id.clone())
        .build_with_children(layouter, |layouter, slider_id| {
            let Some(interaction) = layouter.get_interaction_current_scope().cloned() else {
                return;
            };
            // let Some(interaction) = layouter
            //     .get_interaction_absolute(slider_id.clone())
            //     .cloned()
            // else {
            //     return;
            // };

            let slider_width = layouter
                .get_elem_current_scope()
                .map_or(0.0, |elem| elem.size[0]);
            let handle_width = layouter
                .get_elem_relative(slider_handle_id.clone())
                .map_or(0.0, |elem| elem.size[0]);

            // we shrink the range by a half handle on both sides
            if interaction.active {
                // only let slider go from 0 --> slider width - handle width
                // also shift by half a handle to center it
                let handle_center = interaction.mouse_pos_relative[0];
                let handle_shifted = handle_center - handle_width / 2.0;
                let remaining_slider_width = slider_width - handle_width;
                let slider_value = handle_shifted / remaining_slider_width;
                normalized_value = slider_value.clamp(0.0, 1.0);
            }

            let offset = normalized_value * (slider_width - handle_width);

            UIElement::new()
                .with_sizing_x(Fixed(offset))
                .build(layouter);

            handle
                .with_id(slider_handle_id)
                .with_consume_hot(false)
                .with_consume_active(false)
                .with_override_active(interaction.active)
                .build(layouter);

            // update value
            *value = remap(normalized_value, 0.0, 1.0, min, max);
        })
}

pub fn remap(value: f32, in_min: f32, in_max: f32, out_min: f32, out_max: f32) -> f32 {
    out_min + (value - in_min) * (out_max - out_min) / (in_max - in_min)
}

pub fn approach(from: f32, to: f32, amount: f32) -> f32 {
    debug_assert!(amount >= 0.0);
    if to > from {
        (from + amount).min(to)
    } else {
        (from - amount).max(to)
    }
}

pub fn lerp_color(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t.clamp(0.0, 1.0))
}
