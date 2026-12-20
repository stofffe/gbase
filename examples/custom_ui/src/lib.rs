mod ui_font;
mod ui_layout;
mod ui_renderer;
mod widgets;
use crate::{
    ui_font::{FontTextMeasurer, UIFonts},
    ui_layout::{
        layouter::{self, UILayouter},
        Alignment::Center,
        LayoutDirection::{LeftToRight, TopToBottom},
        Sizing::{Fit, Fixed, Grow, Percent},
        UIElement, UIElementId, UIInput,
    },
    ui_renderer::UIRenderer,
    widgets::{slider_advanced, slider_fixed},
};
use gbase::{
    asset::{self, AssetCache},
    glam::{vec4, Vec4},
    input::{self, MouseButton},
    render::{self, SamplerBuilder},
    time, wgpu, CallbackResult, Callbacks, Context,
};

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn run() {
    gbase::run::<App>();
}

const RED: Vec4 = vec4(1.0, 0.0, 0.0, 1.0);
const GREEN: Vec4 = vec4(0.0, 1.0, 0.0, 1.0);
const BLUE: Vec4 = vec4(0.0, 0.0, 1.0, 1.0);
const WHITE: Vec4 = vec4(1.0, 1.0, 1.0, 1.0);
const BLACK: Vec4 = vec4(0.0, 0.0, 0.0, 1.0);
const GREY: Vec4 = vec4(0.5, 0.5, 0.5, 1.0);

struct App {
    renderer: UIRenderer,
    layouter: UILayouter,
    fonts: UIFonts,

    slider_value: f32,
}

impl Callbacks for App {
    #[no_mangle]
    fn init_ctx() -> gbase::ContextBuilder {
        gbase::ContextBuilder::new().vsync(true).assets_path(".")
    }
    #[no_mangle]
    fn new(ctx: &mut Context, cache: &mut asset::AssetCache) -> Self {
        let renderer = UIRenderer::new(ctx, cache, "assets/fonts/font.ttf", 256, 4 * 4096);
        let layouter = UILayouter::new();
        let fonts = UIFonts::new(
            renderer.font_handle.clone(),
            renderer.font_atlas_handle.clone(),
        );
        Self {
            renderer,
            layouter,
            fonts,

            slider_value: 0.0,
        }
    }

    #[no_mangle]
    fn render_egui(
        &mut self,
        ctx: &mut Context,
        _cache: &mut asset::AssetCache,
        egui_ctx: &mut gbase::egui_ui::EguiContext,
    ) -> CallbackResult {
        // tracing::info!("typeid for font loader {:?}", TypeId::of::<FontLoader>());

        let Ok(font_atlas) = _cache.get_asset(&self.renderer.font_atlas_handle).cloned() else {
            return CallbackResult::Continue;
        };

        let image_view = render::TextureViewBuilder::new(font_atlas.texture);
        let texture_id =
            egui_ctx.register_wgpu_texture_cached(ctx, image_view, SamplerBuilder::new());

        // egui::Window::new("font atlas").show(egui_ctx.ctx(), |ui| {
        //     ui.image(SizedTexture::new(texture_id, [512.0, 512.0]));
        // });

        CallbackResult::Continue
    }

    #[no_mangle]
    fn render(
        &mut self,
        ctx: &mut Context,
        cache: &mut asset::AssetCache,
        screen_view: &wgpu::TextureView,
    ) -> CallbackResult {
        let screen_size = render::surface_size(ctx);

        let mut text_measurer = FontTextMeasurer {
            fonts: &self.fonts,
            cache,
        };

        let dt = time::delta_time(ctx);
        let mouse_pos = input::mouse_pos(ctx).to_array();
        let mouse_pressed = input::mouse_button_just_pressed(ctx, MouseButton::Left);
        let mouse_down = input::mouse_button_pressed(ctx, MouseButton::Left);
        let mouse_released = input::mouse_button_released(ctx, MouseButton::Left);
        let input = UIInput::new(dt, mouse_pos, mouse_pressed, mouse_down, mouse_released);

        let slider_min = 100.0;
        let slider_max = 200.0;

        // slider
        self.layouter.start_frame(
            screen_size.width as f32,
            screen_size.height as f32,
            input,
            &mut text_measurer,
            |layouter| {
                // UIElement::new().with_id("A").build_with_children(
                //     layouter,
                //     |layouter, interaction| {
                //         UIElement::new().build_with_children(layouter, |layouter, interaction| {
                //             UIElement::new().with_id("C").build_with_children(
                //                 layouter,
                //                 |layouter, interaction| {
                //                     UIElement::new()
                //                         .with_id("D")
                //                         .build_with_children(layouter, |layouter, interaction| {});
                //                 },
                //             );
                //         });
                //     },
                // );

                UIElement::new()
                    .with_sizing_x(Grow)
                    .with_sizing_y(Fit)
                    .with_layout_direction(LeftToRight)
                    .with_child_gap(20.0)
                    .with_padding(30.0)
                    .with_layout_direction(TopToBottom)
                    .build_with_children(layouter, |layouter, _| {
                        slider_fixed(layouter, slider_min, slider_max, &mut self.slider_value);
                        slider_advanced(
                            layouter,
                            slider_min,
                            slider_max,
                            &mut self.slider_value,
                            // container
                            UIElement::new()
                                .with_id("slideradv")
                                .with_sizing_x(Grow)
                                .with_sizing_y(Fixed(50.0))
                                .with_color(GREY)
                                .with_alignment_y(Center)
                                .with_border_radius(5.0),
                            // handle
                            UIElement::new()
                                .with_sizing_y(Percent(0.75))
                                .with_sizing_x(Fixed(50.0))
                                .with_color([0.16, 0.17, 0.20, 1.0])
                                .with_hover_color([0.23, 0.27, 0.34, 1.0])
                                .with_active_color([0.30, 0.38, 0.52, 1.0])
                                .with_border_radius(10.0),
                        );

                        UIElement::new()
                            .with_sizing_x(Fit)
                            .with_sizing_y(Fit)
                            .with_text(self.slider_value.to_string())
                            .with_text_color(WHITE)
                            .with_font_size(48)
                            .build(layouter);

                        if UIElement::new()
                            .with_id("reset btn")
                            .with_sizing_x(Fit)
                            .with_sizing_y(Fit)
                            .with_text("Reset")
                            .with_text_color(WHITE)
                            .with_font_size(36)
                            .with_border_radius(20.0)
                            .with_padding(15.0)
                            .with_color([0.16, 0.17, 0.20, 1.0])
                            .with_hover_color([0.23, 0.27, 0.34, 1.0])
                            .with_active_color([0.30, 0.38, 0.52, 1.0])
                            .build(layouter)
                            .interaction
                            .expect("element had no interaction")
                            .clicked
                        {
                            self.slider_value = (slider_min + slider_max) * 0.5;
                        };

                        // UIElement::new()
                        //     .with_id("hover test outside")
                        //     .with_sizing_x(Fixed(200.0))
                        //     .with_sizing_y(Fixed(200.0))
                        //     .with_color(BLUE)
                        //     .with_hover_color(GREEN)
                        //     .with_border_radius(10.0)
                        //     .with_alignment_x(Center)
                        //     .with_alignment_y(Center)
                        //     .build_with_children(layouter, |layouter, _| {
                        //         UIElement::new()
                        //             .with_id("hover test")
                        //             .with_sizing_x(Fixed(100.0))
                        //             .with_sizing_y(Fixed(100.0))
                        //             .with_color([0.16, 0.17, 0.20, 1.0])
                        //             .with_hover_color([0.23, 0.27, 0.34, 1.0])
                        //             .with_active_color([0.30, 0.38, 0.52, 1.0])
                        //             .with_hover_animation_duration(0.15)
                        //             .with_active_animation_duration(0.08)
                        //             .with_border_radius(10.0)
                        //             .build(layouter);
                        //     });
                    });
            },
        );

        // tracing::info!("active  {}", self.layouter.last_active_elem);

        // // text
        // self.layouter.start_frame(
        //     screen_size.width as f32,
        //     screen_size.height as f32,
        //     input,
        //     &mut text_measurer,
        //     |layouter| {
        //         UIElement::new()
        //             .with_sizing_x(Sizing::Fixed(1200.0))
        //             .with_sizing_y(Sizing::Fit)
        //             .with_background_color(GREY)
        //             .with_padding(10.0)
        //             .with_child_gap(10.0)
        //             .build_with_children(layouter, |layouter, _interaction| {
        //                 let inter = UIElement::new()
        //                     .with_text(
        //                         "Hello     my name is not bobbyyy Hello my name is not bobbyyy Hello my name is not bobbyyy",
        //                     )
        //                     .with_font_size(64)
        //                     .with_padding(Padding::all(20.0))
        //                     .with_background_color(BLUE)
        //                     .with_id("slider")
        //                     .build(layouter).interaction;
        //                 if inter.active {
        //                     tracing::info!("RELATIVE {:?}", inter.mouse_pos_relative);
        //                     tracing::info!("NORMALIZED {:?}", inter.mouse_pos_relative_normalized);
        //                 }
        //                 if UIElement::new()
        //                     .with_sizing_x(Sizing::Fixed(400.0))
        //                     .with_sizing_y(Sizing::Grow)
        //                     .with_background_color(GREEN)
        //                     .with_border_radius(100.0)
        //                     .with_id("GREEN")
        //                     .build(layouter).interaction.hovered {
        //                         tracing::info!("GREEN HOVERED");
        //                     };
        //                 if UIElement::new()
        //                     .with_text("ab cd 123")
        //                     .with_font_size(128)
        //                     .with_padding(Padding::all(40.0))
        //                     .with_background_color(BLUE)
        //                     .with_id("hello")
        //                     .build(layouter).interaction.pressed {
        //                         tracing::info!("ABC PRESSED");
        //                 }
        //             });
        //     },
        // );

        // UIElement::new()
        //     .sizing_x(Sizing::Grow)
        //     .sizing_y(Sizing::Grow)
        //     .layout_direction(LayoutDirection::TopToBottom)
        //     .draw_with_children(&mut self.layouter, |layouter| {
        //         UIElement::new()
        //             .sizing_x(Sizing::Grow)
        //             .sizing_y(Sizing::Fit)
        //             .padding(Padding::new(20.0, 20.0, 20.0, 20.0))
        //             .child_gap(20.0)
        //             .background_color(vec4(0.2, 0.2, 0.2, 1.0))
        //             .draw_with_children(layouter, |layouter| {
        //                 UIElement::new()
        //                     .background_color(vec4(1.0, 0.0, 1.0, 1.0))
        //                     .text("Hello brooo")
        //                     // .font(times_new_roman_font_id)
        //                     .font_size(32)
        //                     .draw(layouter);
        //                 UIElement::new()
        //                     .sizing_x(Sizing::Fixed(100.0))
        //                     .sizing_y(Sizing::Fixed(100.0))
        //                     .background_color(vec4(1.0, 1.0, 1.0, 1.0))
        //                     .draw(layouter);
        //                 UIElement::new().sizing_x(Sizing::Grow).draw(layouter);
        //                 UIElement::new()
        //                     .sizing_x(Sizing::Fixed(100.0))
        //                     .sizing_y(Sizing::Fixed(100.0))
        //                     .background_color(vec4(1.0, 1.0, 1.0, 1.0))
        //                     .draw(layouter);
        //                 UIElement::new()
        //                     .sizing_x(Sizing::Fixed(100.0))
        //                     .sizing_y(Sizing::Fixed(100.0))
        //                     .background_color(vec4(1.0, 1.0, 1.0, 1.0))
        //                     .draw(layouter);
        //             });
        //         UIElement::new()
        //             .sizing_x(Sizing::Grow)
        //             .sizing_y(Sizing::Grow)
        //             .background_color(vec4(0.1, 0.1, 0.1, 1.0))
        //             .draw_with_children(layouter, |layouter| {
        //                 UIElement::new()
        //                     .sizing_x(Sizing::Percent(0.2))
        //                     .sizing_y(Sizing::Grow)
        //                     .background_color(vec4(0.6, 0.6, 0.6, 1.0))
        //                     .draw_with_children(layouter, |layouter| {});
        //                 UIElement::new()
        //                     .sizing_x(Sizing::Grow)
        //                     .sizing_y(Sizing::Grow)
        //                     .draw_with_children(layouter, |layouter| {});
        //             });
        //         UIElement::new()
        //             .sizing_x(Sizing::Grow)
        //             .sizing_y(Sizing::Fit)
        //             .background_color(vec4(0.2, 0.2, 0.2, 1.0))
        //             .draw_with_children(layouter, |layouter| {
        //                 UIElement::new()
        //                     .sizing_x(Sizing::Fixed(100.0))
        //                     .sizing_y(Sizing::Fixed(100.0))
        //                     .background_color(vec4(0.2, 0.2, 0.2, 1.0))
        //                     .draw(layouter);
        //             });
        //     });

        self.renderer.render(
            ctx,
            cache,
            &self.layouter,
            screen_view,
            render::surface_format(ctx),
        );

        CallbackResult::Continue
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl App {
    #[no_mangle]
    fn hot_reload(&mut self, _ctx: &mut Context, _cache: &mut AssetCache) {
        Self::init_ctx().init_logging();
    }
}
