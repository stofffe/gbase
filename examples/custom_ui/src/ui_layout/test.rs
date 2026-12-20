use core::f32;

use gbase::glam::vec4;

use crate::{
    ui_font::TextMeasurer,
    ui_layout::{
        layouter::UILayouter,
        Alignment, Axis,
        LayoutDirection::{self, LeftToRight, TopToBottom},
        Padding,
        Sizing::{self, Fit, Fixed, Grow, Percent},
        TextLayoutResult, TextSizeResult, UIElement, UIInput,
    },
};

struct TestTextMeasurer {
    char_width: f32,
    char_height: f32,
}

impl TestTextMeasurer {
    pub fn new() -> Self {
        Self {
            char_width: 10.0,
            char_height: 10.0,
        }
    }
}

impl TextMeasurer for TestTextMeasurer {
    fn calculate_preferred_text_size(
        &mut self,
        text: &str,
        _font_size: u32,
        _wrap_on_newline: bool,
    ) -> TextSizeResult {
        let mut min_width = f32::MAX;
        let mut max_width = 0.0;

        let space_width = self.char_width;

        for word in text.split_whitespace() {
            let word_width = self.char_width * word.len() as f32;
            min_width = min_width.min(word_width);
            max_width += word_width;
            max_width += space_width;
        }

        max_width -= space_width;

        TextSizeResult {
            min_width,
            max_width,

            min_height: self.char_height,
            max_height: self.char_height,
        }
    }

    fn layout_text(&mut self, text: &str, _font_size: u32, max_width: f32) -> TextLayoutResult {
        let mut line_width = 0.0;
        let mut max_line_width = 0.0f32;
        let mut lines = 0;

        let space_width = self.char_width;

        for word in text.split_whitespace() {
            let word_width = self.char_width * word.len() as f32;

            if line_width > 0.0 {
                line_width += space_width;
            }

            // wrap
            if line_width + word_width > max_width {
                lines += 1;
                line_width -= space_width;
                max_line_width = max_line_width.max(line_width);
                line_width = 0.0;
            }

            line_width += word_width;
        }

        max_line_width = max_line_width.max(line_width);

        let height = (lines + 1) as f32 * self.char_height;
        let width = max_line_width;

        TextLayoutResult {
            width,
            height,
            glyphs: Vec::new(),
        }
    }
}

const DEFAULT_ROOT_WIDTH: f32 = 1000.0;
const DEFAULT_ROOT_HEIGHT: f32 = 1000.0;
const DEFAULT_INPUT: UIInput = UIInput::new(0.0, [0.0, 0.0], false, false, false);

#[test]
fn multiple_top_level() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new().with_sizing_x(Fixed(300.0)).build(layouter);
            // 2
            UIElement::new().with_sizing_x(Fixed(200.0)).build(layouter);
        },
    );

    let elements = layouter.elements();
    assert_eq!(elements[1].size[0], 300.0);
    assert_eq!(elements[2].size[0], 200.0);

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[2].pos[0], 300.0);
}

//
// Fixed
//

#[test]
fn fixed_in_root() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(200.0))
                .with_sizing_y(Fixed(100.0))
                .build(layouter);
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 200.0);
    assert_eq!(elements[1].size[1], 100.0);
}

#[test]
fn fixed_in_fixed() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(500.0))
                .with_sizing_y(Fixed(600.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(200.0))
                        .with_sizing_y(Fixed(300.0))
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 500.0);
    assert_eq!(elements[1].size[1], 600.0);

    assert_eq!(elements[2].size[0], 200.0);
    assert_eq!(elements[2].size[1], 300.0);
}

#[test]
fn fixed_in_fit() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fit)
                .with_sizing_y(Fit)
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(200.0))
                        .with_sizing_y(Fixed(300.0))
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 200.0);
    assert_eq!(elements[1].size[1], 300.0);

    assert_eq!(elements[2].size[0], 200.0);
    assert_eq!(elements[2].size[1], 300.0);
}

#[test]
fn fixed_in_percent() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Percent(0.5))
                .with_sizing_y(Percent(0.6))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(200.0))
                        .with_sizing_y(Fixed(300.0))
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 500.0);
    assert_eq!(elements[1].size[1], 600.0);

    assert_eq!(elements[2].size[0], 200.0);
    assert_eq!(elements[2].size[1], 300.0);
}

#[test]
fn fixed_in_grow() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Grow)
                .with_sizing_y(Grow)
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(200.0))
                        .with_sizing_y(Fixed(300.0))
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], DEFAULT_ROOT_WIDTH);
    assert_eq!(elements[1].size[1], DEFAULT_ROOT_HEIGHT);

    assert_eq!(elements[2].size[0], 200.0);
    assert_eq!(elements[2].size[1], 300.0);
}

#[test]
fn fixed_overflow_stays_fixed() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(300.0, 300.0, input, &mut measurer, |layouter| {
        // 1
        UIElement::new()
            .with_sizing_x(Fixed(400.0))
            .with_sizing_y(Fixed(200.0))
            .build(layouter);
    });

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 400.0);
    assert_eq!(elements[1].size[1], 200.0);
}

#[test]
fn fixed_in_fit_in_fit() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fit)
                .with_sizing_y(Fit)
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new().with_sizing_x(Fit).build_with_children(
                        layouter,
                        |layouter, _interaction| {
                            // 3
                            UIElement::new()
                                .with_sizing_x(Fixed(100.0))
                                .with_sizing_y(Fixed(200.0))
                                .build(layouter)
                        },
                    )
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 100.0);
    assert_eq!(elements[1].size[1], 200.0);

    assert_eq!(elements[2].size[0], 100.0);
    assert_eq!(elements[2].size[1], 200.0);

    assert_eq!(elements[3].size[0], 100.0);
    assert_eq!(elements[3].size[1], 200.0);
}

//
// Fit
//

#[test]
fn fit_in_root() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fit)
                .with_sizing_y(Fit)
                .build(layouter);
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 0.0);
    assert_eq!(elements[1].size[1], 0.0);
}

#[test]
fn fit_in_fixed() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(LeftToRight)
                .with_sizing_x(Fixed(200.0))
                .with_sizing_y(Fixed(300.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fit)
                        .with_sizing_y(Fit)
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 200.0);
    assert_eq!(elements[1].size[1], 300.0);

    assert_eq!(elements[2].size[0], 0.0);
    assert_eq!(elements[2].size[1], 0.0);
}

#[test]
fn fit_in_fit() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(LeftToRight)
                .with_sizing_x(Fit)
                .with_sizing_y(Fit)
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fit)
                        .with_sizing_y(Fit)
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 0.0);
    assert_eq!(elements[1].size[1], 0.0);

    assert_eq!(elements[2].size[0], 0.0);
    assert_eq!(elements[2].size[1], 0.0);
}

#[test]
fn fit_in_percent() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(LeftToRight)
                .with_sizing_x(Percent(0.5))
                .with_sizing_y(Percent(0.6))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fit)
                        .with_sizing_y(Fit)
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 500.0);
    assert_eq!(elements[1].size[1], 600.0);

    assert_eq!(elements[2].size[0], 0.0);
    assert_eq!(elements[2].size[1], 0.0);
}

#[test]
fn fit_in_grow() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(LeftToRight)
                .with_sizing_x(Grow)
                .with_sizing_y(Grow)
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fit)
                        .with_sizing_y(Fit)
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], DEFAULT_ROOT_WIDTH);
    assert_eq!(elements[1].size[1], DEFAULT_ROOT_HEIGHT);

    assert_eq!(elements[2].size[0], 0.0);
    assert_eq!(elements[2].size[1], 0.0);
}

//
// Percent
//

#[test]
fn percent_in_root() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Percent(0.3))
                .with_sizing_y(Percent(0.7))
                .build(layouter);
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 300.0);
    assert_eq!(elements[1].size[1], 700.0);
}

#[test]
fn percent_in_fixed() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(400.0))
                .with_sizing_y(Fixed(600.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Percent(0.5))
                        .with_sizing_y(Percent(0.8))
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 400.0);
    assert_eq!(elements[1].size[1], 600.0);

    assert_eq!(elements[2].size[0], 200.0);
    assert_eq!(elements[2].size[1], 480.0);
}

#[test]
fn percent_in_fit() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fit)
                .with_sizing_y(Fit)
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Percent(0.5))
                        .with_sizing_y(Percent(0.9))
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 0.0);
    assert_eq!(elements[1].size[1], 0.0);

    assert_eq!(elements[2].size[0], 0.0);
    assert_eq!(elements[2].size[1], 0.0);
}

#[test]
fn percent_in_percent() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Percent(0.5))
                .with_sizing_y(Percent(0.7))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Percent(0.5))
                        .with_sizing_y(Percent(1.0))
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 500.0);
    assert_eq!(elements[1].size[1], 700.0);

    assert_eq!(elements[2].size[0], 250.0);
    assert_eq!(elements[2].size[1], 700.0);
}

#[test]
fn percent_in_grow() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            UIElement::new()
                .with_sizing_x(Grow)
                .with_sizing_y(Grow)
                .build_with_children(layouter, |layouter, _interaction| {
                    UIElement::new()
                        .with_sizing_x(Percent(0.5))
                        .with_sizing_y(Percent(0.9))
                        .build(layouter) // 2
                }); // 1
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], DEFAULT_ROOT_WIDTH);
    assert_eq!(elements[1].size[1], DEFAULT_ROOT_HEIGHT);

    assert_eq!(elements[2].size[0], 500.0);
    assert_eq!(elements[2].size[1], 900.0);
}

#[test]
fn percent_in_grow_in_fixed() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(1000.0))
                .with_sizing_y(Fixed(1000.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Grow)
                        .with_sizing_y(Grow)
                        .build_with_children(layouter, |layouter, _interaction| {
                            // 3
                            UIElement::new()
                                .with_sizing_x(Percent(0.5))
                                .with_sizing_y(Percent(0.9))
                                .build(layouter)
                        });
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 1000.0);
    assert_eq!(elements[1].size[1], 1000.0);

    assert_eq!(elements[2].size[0], 1000.0);
    assert_eq!(elements[2].size[1], 1000.0);

    assert_eq!(elements[3].size[0], 500.0);
    assert_eq!(elements[3].size[1], 900.0);
}

//
// Grow
//

#[test]
fn grow_in_root() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Grow)
                .with_sizing_y(Grow)
                .build(layouter);
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], DEFAULT_ROOT_WIDTH);
    assert_eq!(elements[1].size[1], DEFAULT_ROOT_HEIGHT);
}

#[test]
fn grow_in_fixed() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(200.0))
                .with_sizing_y(Fixed(100.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Grow)
                        .with_sizing_y(Grow)
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 200.0);
    assert_eq!(elements[1].size[1], 100.0);

    assert_eq!(elements[2].size[0], 200.0);
    assert_eq!(elements[2].size[1], 100.0);
}

#[test]
fn grow_in_fit() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fit)
                .with_sizing_y(Fit)
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Grow)
                        .with_sizing_y(Grow)
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 0.0);
    assert_eq!(elements[1].size[1], 0.0);

    assert_eq!(elements[2].size[0], 0.0);
    assert_eq!(elements[2].size[1], 0.0);
}

#[test]
fn grow_in_percent() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Percent(0.4))
                .with_sizing_y(Percent(0.2))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Grow)
                        .with_sizing_y(Grow)
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 400.0);
    assert_eq!(elements[1].size[1], 200.0);

    assert_eq!(elements[2].size[0], 400.0);
    assert_eq!(elements[2].size[1], 200.0);
}

#[test]
fn grow_in_grow() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Grow)
                .with_sizing_y(Grow)
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Grow)
                        .with_sizing_y(Grow)
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], DEFAULT_ROOT_WIDTH);
    assert_eq!(elements[1].size[1], DEFAULT_ROOT_HEIGHT);

    assert_eq!(elements[1].size[0], DEFAULT_ROOT_WIDTH);
    assert_eq!(elements[1].size[1], DEFAULT_ROOT_HEIGHT);
}

#[test]
fn grow_distribution_main_axis() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(LeftToRight)
                .with_sizing_x(Fixed(400.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new().with_sizing_x(Grow).build(layouter);
                    // 3
                    UIElement::new().with_sizing_x(Grow).build(layouter);
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[2].size[0], 200.0);
    assert_eq!(elements[3].size[0], 200.0);
}

#[test]
fn grow_distribution_cross_axis() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(LeftToRight)
                .with_sizing_y(Fixed(300.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new().with_sizing_y(Grow).build(layouter);
                    // 3
                    UIElement::new().with_sizing_y(Grow).build(layouter);
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[2].size[1], 300.0);
    assert_eq!(elements[3].size[1], 300.0);
}

#[test]
fn grow_can_shrink() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(LeftToRight)
                .with_sizing_x(Fixed(300.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new().with_sizing_x(Grow).build(layouter);
                    // 3
                    UIElement::new()
                        .with_sizing_x(Grow)
                        .with_min_x(200.0)
                        .with_min_y(300.0)
                        .build(layouter);
                });
        },
    );

    let elements = layouter.elements();

    // elem2 will initally grow to 150
    // elem3 will then grow to 150 but min size will make it 200
    // elem2 will then shrink to 100
    assert_eq!(elements[2].size[0], 100.0);
    assert_eq!(elements[3].size[0], 200.0);
}

//
// Text
//

#[test]
fn text_with_fit() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    let text_with_space = "hello duuude";
    let text_without_space = "yooo";

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fit)
                .with_sizing_y(Fit)
                .with_text(text_with_space)
                .build(layouter);
            // 2
            UIElement::new()
                .with_sizing_x(Fit)
                .with_sizing_y(Fit)
                .with_text(text_without_space)
                .build(layouter);
        },
    );

    let elements = layouter.elements();

    assert_eq!(
        elements[1].size[0],
        measurer.char_width * text_with_space.len() as f32
    );
    assert_eq!(elements[1].size[1], measurer.char_height);

    assert_eq!(
        elements[2].size[0],
        measurer.char_width * text_without_space.len() as f32
    );
    assert_eq!(elements[2].size[1], measurer.char_height);
}

#[test]
fn text_with_fixed_width() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    // will wrap every 5 chars
    // hello
    // bro
    let text = "hello bro";

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(50.0))
                .with_sizing_y(Fit)
                .with_text(text)
                .build(layouter);
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 50.0);
    assert_eq!(elements[1].size[1], measurer.char_height * 2.0);
}

#[test]
fn text_distribution() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    // will wrap every 5 chars
    // hello
    // bro i
    // saw
    // a rad
    // electric
    // bike
    let text1 = "hello bro i saw a rad electric bike";

    // will wrap every 5 chars
    // hello
    // bro
    let text2 = "hello bro";

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(100.0))
                .with_sizing_y(Fit)
                .with_layout_direction(LeftToRight)
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fit)
                        .with_sizing_y(Fit)
                        .with_text(text1)
                        .build(layouter);
                    // 3
                    UIElement::new()
                        .with_sizing_x(Fit)
                        .with_sizing_y(Fit)
                        .with_text(text2)
                        .build(layouter);
                });
        },
    );

    let elements = layouter.elements();

    let wrapped_text1_height = measurer.char_height * 6.0;
    let wrapped_text2_height = measurer.char_height * 2.0;

    assert_eq!(elements[1].size[0], 100.0);
    assert_eq!(elements[1].size[1], wrapped_text1_height);

    assert_eq!(elements[2].size[0], 50.0);
    assert_eq!(elements[2].size[1], wrapped_text1_height);

    assert_eq!(elements[3].size[0], 50.0);
    assert_eq!(elements[3].size[1], wrapped_text2_height);
}

#[test]
fn text_in_fixed_width() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    // will wrap every 5 chars
    // hello
    // bro i
    // saw
    // a rad
    // electric
    // bike
    let text = "hello bro i saw a rad electric bike";

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(50.0))
                .with_sizing_y(Fit)
                .with_layout_direction(LeftToRight)
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fit)
                        .with_sizing_y(Fit)
                        .with_text(text)
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    let wrapped_text_height = measurer.char_height * 6.0;

    assert_eq!(elements[1].size[0], 50.0);
    assert_eq!(elements[1].size[1], wrapped_text_height);

    assert_eq!(elements[2].size[0], 50.0);
    assert_eq!(elements[2].size[1], wrapped_text_height);
}

#[test]
fn text_in_fixed_with_many_children() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    // will wrap every 5 chars
    // hello
    // bro i
    // saw
    // a rad
    // electric
    // bike
    let text = "hello bro i saw a rad electric bike";
    let wrapped_text_height = measurer.char_height * 6.0;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(300.0))
                .with_sizing_y(Fit)
                .with_layout_direction(LeftToRight)
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(100.0))
                        .with_sizing_y(Grow)
                        .build(layouter);
                    // 3
                    UIElement::new().with_text(text).build(layouter);
                    // 4
                    UIElement::new()
                        .with_sizing_x(Fixed(150.0))
                        .with_sizing_y(Fit)
                        .build(layouter);
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 300.0);
    assert_eq!(elements[1].size[1], wrapped_text_height);

    assert_eq!(elements[2].size[0], 100.0);
    assert_eq!(elements[2].size[1], wrapped_text_height);

    assert_eq!(elements[3].size[0], 50.0);
    assert_eq!(elements[3].size[1], wrapped_text_height);

    assert_eq!(elements[4].size[0], 150.0);
    assert_eq!(elements[4].size[1], 0.0);
}

//
// Padding
//

#[test]
fn grow_in_fixed_with_padding() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    let padding = Padding::all(10.0);

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(200.0))
                .with_sizing_y(Fixed(100.0))
                .with_padding(padding)
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Grow)
                        .with_sizing_y(Grow)
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    // size

    assert_eq!(elements[1].size[0], 200.0);
    assert_eq!(elements[1].size[1], 100.0);

    assert_eq!(elements[2].size[0], 200.0 - padding.horizontal_sum());
    assert_eq!(elements[2].size[1], 100.0 - padding.vertical_sum());

    // pos

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[1].pos[1], 0.0);

    assert_eq!(elements[2].pos[0], padding.left);
    assert_eq!(elements[2].pos[1], padding.top);
}

#[test]
fn percent_in_fixed_with_padding() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    let padding = Padding::all(10.0);

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(200.0))
                .with_sizing_y(Fixed(100.0))
                .with_padding(padding)
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Percent(0.5))
                        .with_sizing_y(Percent(0.9))
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    // size

    assert_eq!(elements[1].size[0], 200.0);
    assert_eq!(elements[1].size[1], 100.0);

    assert_eq!(
        elements[2].size[0],
        (200.0 - padding.horizontal_sum()) * 0.5
    );
    assert_eq!(elements[2].size[1], (100.0 - padding.vertical_sum()) * 0.9);

    // pos

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[1].pos[1], 0.0);

    assert_eq!(elements[2].pos[0], padding.left);
    assert_eq!(elements[2].pos[1], padding.top);
}

#[test]
fn text_with_padding() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    // should wrap after 8 chars
    // a b c d
    // e f g h
    // i
    let text = "a b c d e f g h i";
    let wrapped_text_height = measurer.char_height * 3.0;
    let padding = Padding::all(10.0);

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(100.0))
                .with_sizing_y(Fit)
                .with_text(text)
                .with_padding(padding)
                .build(layouter);
        },
    );

    let elements = layouter.elements();

    // size

    assert_eq!(elements[1].size[0], 100.0);
    assert_eq!(
        elements[1].size[1],
        wrapped_text_height + padding.vertical_sum(),
    );
}

#[test]
fn text_with_padding_in_fixed_with_padding() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    // should wrap after 8 chars
    // |a b c d|
    // e f g h
    // i
    let text = "a b c d e f g h i";
    let wrapped_text_height = measurer.char_height * 3.0;
    let fixed_padding = Padding::all(10.0);
    let text_padding = Padding::all(10.0);

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(100.0))
                .with_sizing_y(Fit)
                .with_padding(fixed_padding)
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_text(text)
                        .with_padding(text_padding)
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    // size

    assert_eq!(elements[1].size[0], 100.0);
    assert_eq!(
        elements[1].size[1],
        wrapped_text_height + text_padding.vertical_sum() + fixed_padding.vertical_sum() // because fit
    ); // expected 90 got 70

    assert_eq!(elements[2].size[0], 100.0 - text_padding.horizontal_sum());
    assert_eq!(
        elements[2].size[1],
        wrapped_text_height + text_padding.vertical_sum()
    );

    // pos

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[1].pos[1], 0.0);

    assert_eq!(elements[2].pos[0], fixed_padding.left);
    assert_eq!(elements[2].pos[1], fixed_padding.top);

    assert_eq!(
        elements[2].content_pos(Axis::X),
        fixed_padding.left + text_padding.left
    );
    assert_eq!(
        elements[2].content_pos(Axis::Y),
        fixed_padding.top + text_padding.top
    );
}

//
// Max override
//

#[test]
fn fixed_larger_than_max_size() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(400.0))
                .with_sizing_y(Fixed(600.0))
                .with_max_x(180.0)
                .with_max_y(220.0)
                .build(layouter);
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 180.0);
    assert_eq!(elements[1].size[1], 220.0); // 1001
}

#[test]
fn fit_larger_than_max_size() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fit)
                .with_sizing_y(Fit)
                .with_max_x(180.0)
                .with_max_y(220.0)
                .build(layouter);
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 0.0);
    assert_eq!(elements[1].size[1], 0.0);
}

#[test]
fn grow_larger_than_max_size() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Grow)
                .with_sizing_y(Grow)
                .with_max_x(180.0)
                .with_max_y(220.0)
                .build(layouter);
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 180.0);
    assert_eq!(elements[1].size[1], 220.0);
}

#[test]
fn percent_larger_than_max_size() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Percent(0.5))
                .with_sizing_y(Percent(0.3))
                .with_max_x(180.0)
                .with_max_y(220.0)
                .build(layouter);
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 180.0);
    assert_eq!(elements[1].size[1], 220.0);
}

#[test]
fn fixed_in_fit_larger_than_max_size() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fit)
                .with_sizing_y(Fit)
                .with_max_x(180.0)
                .with_max_y(220.0)
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(300.0))
                        .with_sizing_y(Fixed(400.0))
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 180.0);
    assert_eq!(elements[1].size[1], 220.0);

    // parent bounds should not affect child with fixed size
    assert_eq!(elements[2].size[0], 300.0);
    assert_eq!(elements[2].size[1], 400.0);
}

//
// Min size
//

#[test]
fn fixed_smaller_than_min_size() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(100.0))
                .with_sizing_y(Fixed(200.0))
                .with_min_x(250.0)
                .with_min_y(320.0)
                .build(layouter);
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 250.0);
    assert_eq!(elements[1].size[1], 320.0);
}

#[test]
fn fit_smaller_than_min_size() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fit)
                .with_sizing_y(Fit)
                .with_min_x(250.0)
                .with_min_y(320.0)
                .build(layouter);
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 250.0);
    assert_eq!(elements[1].size[1], 320.0);
}

#[test]
fn percent_smaller_than_min_size() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(100.0))
                .with_sizing_y(Fixed(100.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Percent(0.7))
                        .with_sizing_y(Percent(0.8))
                        .with_min_x(250.0)
                        .with_min_y(320.0)
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 100.0);
    assert_eq!(elements[1].size[1], 100.0);

    assert_eq!(elements[2].size[0], 250.0);
    assert_eq!(elements[2].size[1], 320.0);
}

#[test]
fn grow_smaller_than_min_size() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(100.0))
                .with_sizing_y(Fixed(100.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Grow)
                        .with_sizing_y(Grow)
                        .with_min_x(250.0)
                        .with_min_y(320.0)
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 100.0);
    assert_eq!(elements[1].size[1], 100.0);

    assert_eq!(elements[2].size[0], 250.0);
    assert_eq!(elements[2].size[1], 320.0);
}

//
// Alignment
//

#[test]
fn alignment_x_start_left_to_right() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(LeftToRight)
                .with_alignment_x(Alignment::Start)
                .with_alignment_y(Alignment::Start)
                .with_sizing_x(Fixed(500.0))
                .with_sizing_y(Fixed(700.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(50.0))
                        .with_sizing_y(Fixed(150.0))
                        .build(layouter);
                    // 3
                    UIElement::new()
                        .with_sizing_x(Fixed(100.0))
                        .with_sizing_y(Fixed(50.0))
                        .build(layouter);
                    // 4
                    UIElement::new()
                        .with_sizing_x(Fixed(150.0))
                        .with_sizing_y(Fixed(100.0))
                        .build(layouter);
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[2].pos[0], 0.0);
    assert_eq!(elements[3].pos[0], 50.0);
    assert_eq!(elements[4].pos[0], 150.0);

    assert_eq!(elements[1].pos[1], 0.0);
    assert_eq!(elements[2].pos[1], 0.0);
    assert_eq!(elements[3].pos[1], 0.0);
    assert_eq!(elements[4].pos[1], 0.0);
}

#[test]
fn alignment_x_start_top_to_bottom() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(TopToBottom)
                .with_alignment_x(Alignment::Start)
                .with_alignment_y(Alignment::Start)
                .with_sizing_x(Fixed(500.0))
                .with_sizing_y(Fixed(700.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(50.0))
                        .with_sizing_y(Fixed(150.0))
                        .build(layouter);
                    // 3
                    UIElement::new()
                        .with_sizing_x(Fixed(100.0))
                        .with_sizing_y(Fixed(50.0))
                        .build(layouter);
                    // 4
                    UIElement::new()
                        .with_sizing_x(Fixed(150.0))
                        .with_sizing_y(Fixed(100.0))
                        .build(layouter);
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[2].pos[0], 0.0);
    assert_eq!(elements[3].pos[0], 0.0);
    assert_eq!(elements[4].pos[0], 0.0);

    assert_eq!(elements[1].pos[1], 0.0);
    assert_eq!(elements[2].pos[1], 0.0);
    assert_eq!(elements[3].pos[1], 150.0);
    assert_eq!(elements[4].pos[1], 200.0);
}

#[test]
fn alignment_x_center_left_to_right() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(LeftToRight)
                .with_alignment_x(Alignment::Center)
                .with_alignment_y(Alignment::Start)
                .with_sizing_x(Fixed(500.0))
                .with_sizing_y(Fixed(700.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(50.0))
                        .with_sizing_y(Fixed(150.0))
                        .build(layouter);
                    // 3
                    UIElement::new()
                        .with_sizing_x(Fixed(100.0))
                        .with_sizing_y(Fixed(50.0))
                        .build(layouter);
                    // 4
                    UIElement::new()
                        .with_sizing_x(Fixed(150.0))
                        .with_sizing_y(Fixed(100.0))
                        .build(layouter);
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[2].pos[0], 100.0);
    assert_eq!(elements[3].pos[0], 150.0);
    assert_eq!(elements[4].pos[0], 250.0);

    assert_eq!(elements[1].pos[1], 0.0);
    assert_eq!(elements[2].pos[1], 0.0);
    assert_eq!(elements[3].pos[1], 0.0);
    assert_eq!(elements[4].pos[1], 0.0);
}

#[test]
fn alignment_x_center_top_to_bottom() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(TopToBottom)
                .with_alignment_x(Alignment::Center)
                .with_alignment_y(Alignment::Start)
                .with_sizing_x(Fixed(500.0))
                .with_sizing_y(Fixed(700.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(50.0))
                        .with_sizing_y(Fixed(150.0))
                        .build(layouter);
                    // 3
                    UIElement::new()
                        .with_sizing_x(Fixed(100.0))
                        .with_sizing_y(Fixed(50.0))
                        .build(layouter);
                    // 4
                    UIElement::new()
                        .with_sizing_x(Fixed(150.0))
                        .with_sizing_y(Fixed(100.0))
                        .build(layouter);
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[2].pos[0], 250.0 - 25.0);
    assert_eq!(elements[3].pos[0], 250.0 - 50.0);
    assert_eq!(elements[4].pos[0], 250.0 - 75.0);

    assert_eq!(elements[1].pos[1], 0.0);
    assert_eq!(elements[2].pos[1], 0.0);
    assert_eq!(elements[3].pos[1], 150.0);
    assert_eq!(elements[4].pos[1], 200.0);
}

#[test]
fn alignment_x_end_left_to_right() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(LeftToRight)
                .with_alignment_x(Alignment::End)
                .with_alignment_y(Alignment::Start)
                .with_sizing_x(Fixed(500.0))
                .with_sizing_y(Fixed(700.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(50.0))
                        .with_sizing_y(Fixed(150.0))
                        .build(layouter);
                    // 3
                    UIElement::new()
                        .with_sizing_x(Fixed(100.0))
                        .with_sizing_y(Fixed(50.0))
                        .build(layouter);
                    // 4
                    UIElement::new()
                        .with_sizing_x(Fixed(150.0))
                        .with_sizing_y(Fixed(100.0))
                        .build(layouter);
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[2].pos[0], 200.0);
    assert_eq!(elements[3].pos[0], 250.0);
    assert_eq!(elements[4].pos[0], 350.0);

    assert_eq!(elements[1].pos[1], 0.0);
    assert_eq!(elements[2].pos[1], 0.0);
    assert_eq!(elements[3].pos[1], 0.0);
    assert_eq!(elements[4].pos[1], 0.0);
}

#[test]
fn alignment_x_end_top_to_bottom() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(TopToBottom)
                .with_alignment_x(Alignment::End)
                .with_alignment_y(Alignment::Start)
                .with_sizing_x(Fixed(500.0))
                .with_sizing_y(Fixed(700.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(50.0))
                        .with_sizing_y(Fixed(150.0))
                        .build(layouter);
                    // 3
                    UIElement::new()
                        .with_sizing_x(Fixed(100.0))
                        .with_sizing_y(Fixed(50.0))
                        .build(layouter);
                    // 4
                    UIElement::new()
                        .with_sizing_x(Fixed(150.0))
                        .with_sizing_y(Fixed(100.0))
                        .build(layouter);
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[2].pos[0], 500.0 - 50.0);
    assert_eq!(elements[3].pos[0], 500.0 - 100.0);
    assert_eq!(elements[4].pos[0], 500.0 - 150.0);

    assert_eq!(elements[1].pos[1], 0.0);
    assert_eq!(elements[2].pos[1], 0.0);
    assert_eq!(elements[3].pos[1], 150.0);
    assert_eq!(elements[4].pos[1], 200.0);
}

#[test]
fn alignment_y_start_top_to_bottom() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(TopToBottom)
                .with_alignment_x(Alignment::Start)
                .with_alignment_y(Alignment::Start)
                .with_sizing_x(Fixed(500.0))
                .with_sizing_y(Fixed(700.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(50.0))
                        .with_sizing_y(Fixed(150.0))
                        .build(layouter);
                    // 3
                    UIElement::new()
                        .with_sizing_x(Fixed(100.0))
                        .with_sizing_y(Fixed(50.0))
                        .build(layouter);
                    // 4
                    UIElement::new()
                        .with_sizing_x(Fixed(150.0))
                        .with_sizing_y(Fixed(100.0))
                        .build(layouter);
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[2].pos[0], 0.0);
    assert_eq!(elements[3].pos[0], 0.0);
    assert_eq!(elements[4].pos[0], 0.0);

    assert_eq!(elements[1].pos[1], 0.0);
    assert_eq!(elements[2].pos[1], 0.0);
    assert_eq!(elements[3].pos[1], 150.0);
    assert_eq!(elements[4].pos[1], 200.0);
}

#[test]
fn alignment_y_start_left_to_right() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(LeftToRight)
                .with_alignment_x(Alignment::Start)
                .with_alignment_y(Alignment::Start)
                .with_sizing_x(Fixed(500.0))
                .with_sizing_y(Fixed(700.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(50.0))
                        .with_sizing_y(Fixed(150.0))
                        .build(layouter);
                    // 3
                    UIElement::new()
                        .with_sizing_x(Fixed(100.0))
                        .with_sizing_y(Fixed(50.0))
                        .build(layouter);
                    // 4
                    UIElement::new()
                        .with_sizing_x(Fixed(150.0))
                        .with_sizing_y(Fixed(100.0))
                        .build(layouter);
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[2].pos[0], 0.0);
    assert_eq!(elements[3].pos[0], 50.0);
    assert_eq!(elements[4].pos[0], 150.0);

    assert_eq!(elements[1].pos[1], 0.0);
    assert_eq!(elements[2].pos[1], 0.0);
    assert_eq!(elements[3].pos[1], 0.0);
    assert_eq!(elements[4].pos[1], 0.0);
}

#[test]
fn alignment_y_center_top_to_bottom() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(TopToBottom)
                .with_alignment_x(Alignment::Start)
                .with_alignment_y(Alignment::Center)
                .with_sizing_x(Fixed(500.0))
                .with_sizing_y(Fixed(700.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(50.0))
                        .with_sizing_y(Fixed(150.0))
                        .build(layouter);
                    // 3
                    UIElement::new()
                        .with_sizing_x(Fixed(100.0))
                        .with_sizing_y(Fixed(50.0))
                        .build(layouter);
                    // 4
                    UIElement::new()
                        .with_sizing_x(Fixed(150.0))
                        .with_sizing_y(Fixed(100.0))
                        .build(layouter);
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[2].pos[0], 0.0);
    assert_eq!(elements[3].pos[0], 0.0);
    assert_eq!(elements[4].pos[0], 0.0);

    assert_eq!(elements[1].pos[1], 0.0);
    assert_eq!(elements[2].pos[1], 200.0);
    assert_eq!(elements[3].pos[1], 350.0);
    assert_eq!(elements[4].pos[1], 400.0);
}

#[test]
fn alignment_y_center_left_to_right() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(LeftToRight)
                .with_alignment_x(Alignment::Start)
                .with_alignment_y(Alignment::Center)
                .with_sizing_x(Fixed(500.0))
                .with_sizing_y(Fixed(700.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(50.0))
                        .with_sizing_y(Fixed(150.0))
                        .build(layouter);
                    // 3
                    UIElement::new()
                        .with_sizing_x(Fixed(100.0))
                        .with_sizing_y(Fixed(50.0))
                        .build(layouter);
                    // 4
                    UIElement::new()
                        .with_sizing_x(Fixed(150.0))
                        .with_sizing_y(Fixed(100.0))
                        .build(layouter);
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[2].pos[0], 0.0);
    assert_eq!(elements[3].pos[0], 50.0);
    assert_eq!(elements[4].pos[0], 150.0);

    assert_eq!(elements[1].pos[1], 0.0);
    assert_eq!(elements[2].pos[1], 350.0 - 75.0);
    assert_eq!(elements[3].pos[1], 350.0 - 25.0);
    assert_eq!(elements[4].pos[1], 350.0 - 50.0);
}

#[test]
fn alignment_y_end_top_to_bottom() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(TopToBottom)
                .with_alignment_x(Alignment::Start)
                .with_alignment_y(Alignment::End)
                .with_sizing_x(Fixed(500.0))
                .with_sizing_y(Fixed(700.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(50.0))
                        .with_sizing_y(Fixed(150.0))
                        .build(layouter);
                    // 3
                    UIElement::new()
                        .with_sizing_x(Fixed(100.0))
                        .with_sizing_y(Fixed(50.0))
                        .build(layouter);
                    // 4
                    UIElement::new()
                        .with_sizing_x(Fixed(150.0))
                        .with_sizing_y(Fixed(100.0))
                        .build(layouter);
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[2].pos[0], 0.0);
    assert_eq!(elements[3].pos[0], 0.0);
    assert_eq!(elements[4].pos[0], 0.0);

    assert_eq!(elements[1].pos[1], 0.0);
    assert_eq!(elements[2].pos[1], 400.0);
    assert_eq!(elements[3].pos[1], 550.0);
    assert_eq!(elements[4].pos[1], 600.0);
}

#[test]
fn alignment_y_end_left_to_right() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(LeftToRight)
                .with_alignment_x(Alignment::Start)
                .with_alignment_y(Alignment::End)
                .with_sizing_x(Fixed(500.0))
                .with_sizing_y(Fixed(700.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(50.0))
                        .with_sizing_y(Fixed(150.0))
                        .build(layouter);
                    // 3
                    UIElement::new()
                        .with_sizing_x(Fixed(100.0))
                        .with_sizing_y(Fixed(50.0))
                        .build(layouter);
                    // 4
                    UIElement::new()
                        .with_sizing_x(Fixed(150.0))
                        .with_sizing_y(Fixed(100.0))
                        .build(layouter);
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[2].pos[0], 0.0);
    assert_eq!(elements[3].pos[0], 50.0);
    assert_eq!(elements[4].pos[0], 150.0);

    assert_eq!(elements[1].pos[1], 0.0);
    assert_eq!(elements[2].pos[1], 700.0 - 150.0);
    assert_eq!(elements[3].pos[1], 700.0 - 50.0);
    assert_eq!(elements[4].pos[1], 700.0 - 100.0);
}

#[test]
fn alignment_center_left_to_right() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(LeftToRight)
                .with_alignment_x(Alignment::Center)
                .with_alignment_y(Alignment::Center)
                .with_sizing_x(Fixed(500.0))
                .with_sizing_y(Fixed(700.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(100.0))
                        .with_sizing_y(Fixed(200.0))
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[1].pos[1], 0.0);

    assert_eq!(elements[2].pos[0], 250.0 - 50.0);
    assert_eq!(elements[2].pos[1], 350.0 - 100.0);
}

#[test]
fn alignment_center_top_to_bottom() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_layout_direction(TopToBottom)
                .with_alignment_x(Alignment::Center)
                .with_alignment_y(Alignment::Center)
                .with_sizing_x(Fixed(500.0))
                .with_sizing_y(Fixed(700.0))
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(100.0))
                        .with_sizing_y(Fixed(200.0))
                        .build(layouter)
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[1].pos[1], 0.0);

    assert_eq!(elements[2].pos[0], 250.0 - 50.0);
    assert_eq!(elements[2].pos[1], 350.0 - 100.0);
}

//
// Complex
//

#[test]
fn navbar_sidebar_statusbar() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Sizing::Grow)
                .with_sizing_y(Sizing::Grow)
                .with_layout_direction(LayoutDirection::TopToBottom)
                .build_with_children(layouter, |layouter, _interaction| {
                    // 2
                    UIElement::new()
                        .with_sizing_x(Sizing::Grow)
                        .with_sizing_y(Sizing::Fit)
                        .with_color(vec4(0.2, 0.2, 0.2, 1.0))
                        .build_with_children(layouter, |layouter, _interaction| {
                            // 3
                            UIElement::new()
                                .with_sizing_x(Sizing::Fixed(100.0))
                                .with_sizing_y(Sizing::Fixed(100.0))
                                .with_color(vec4(1.0, 1.0, 1.0, 1.0))
                                .build(layouter);
                            // 4

                            UIElement::new().with_sizing_x(Sizing::Grow).build(layouter);
                            // 5
                            UIElement::new()
                                .with_sizing_x(Sizing::Fixed(100.0))
                                .with_sizing_y(Sizing::Fixed(100.0))
                                .with_color(vec4(1.0, 1.0, 1.0, 1.0))
                                .build(layouter);
                            // 6
                            UIElement::new()
                                .with_sizing_x(Sizing::Fixed(100.0))
                                .with_sizing_y(Sizing::Fixed(100.0))
                                .with_color(vec4(1.0, 1.0, 1.0, 1.0))
                                .build(layouter);
                        });

                    // 7
                    UIElement::new()
                        .with_sizing_x(Sizing::Grow)
                        .with_sizing_y(Sizing::Grow)
                        .with_color(vec4(0.1, 0.1, 0.1, 1.0))
                        .build_with_children(layouter, |layouter, _interaction| {
                            // 8
                            UIElement::new()
                                .with_sizing_x(Sizing::Percent(0.2))
                                .with_sizing_y(Sizing::Grow)
                                .with_color(vec4(0.6, 0.6, 0.6, 1.0))
                                .build(layouter);
                            // 9
                            UIElement::new()
                                .with_sizing_x(Sizing::Grow)
                                .with_sizing_y(Sizing::Grow)
                                .build(layouter);
                        });

                    // 10
                    UIElement::new()
                        .with_sizing_x(Sizing::Grow)
                        .with_sizing_y(Sizing::Fit)
                        .with_color(vec4(0.2, 0.2, 0.2, 1.0))
                        .build_with_children(layouter, |layouter, _interaction| {
                            // 11
                            UIElement::new()
                                .with_sizing_x(Sizing::Fixed(100.0))
                                .with_sizing_y(Sizing::Fixed(100.0))
                                .with_color(vec4(0.2, 0.2, 0.2, 1.0))
                                .build(layouter);
                        });
                });
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], DEFAULT_ROOT_WIDTH);
    assert_eq!(elements[1].size[1], DEFAULT_ROOT_HEIGHT);

    assert_eq!(elements[2].size[0], DEFAULT_ROOT_WIDTH);
    assert_eq!(elements[2].size[1], 100.0);

    assert_eq!(elements[7].size[0], DEFAULT_ROOT_WIDTH);
    assert_eq!(elements[7].size[1], 800.0);

    assert_eq!(elements[10].size[0], DEFAULT_ROOT_WIDTH);
    assert_eq!(elements[10].size[1], 100.0);

    assert_eq!(elements[3].size[0], 100.0);
    assert_eq!(elements[3].size[1], 100.0);

    assert_eq!(elements[4].size[0], 700.0);
    assert_eq!(elements[4].size[1], 0.0);

    assert_eq!(elements[5].size[0], 100.0);
    assert_eq!(elements[5].size[1], 100.0);

    assert_eq!(elements[6].size[0], 100.0);
    assert_eq!(elements[6].size[1], 100.0);

    assert_eq!(elements[8].size[0], 200.0);
    assert_eq!(elements[8].size[1], 800.0);

    assert_eq!(elements[9].size[0], 800.0);
    assert_eq!(elements[9].size[1], 800.0);

    assert_eq!(elements[11].size[0], 100.0);
    assert_eq!(elements[11].size[1], 100.0);
}

#[test]
fn slider_and_text_in_root() {
    let mut layouter = UILayouter::new();
    let mut measurer = TestTextMeasurer::new();
    let input = DEFAULT_INPUT;

    let slider_value = 0.3;
    let font_size = 48;
    let line_height = measurer.layout_text(&slider_value.to_string(), font_size, 500.0);

    layouter.start_frame(
        DEFAULT_ROOT_WIDTH,
        DEFAULT_ROOT_HEIGHT,
        input,
        &mut measurer,
        |layouter| {
            // 1
            UIElement::new()
                .with_sizing_x(Fixed(200.0))
                .with_sizing_y(Fixed(50.0))
                .with_id("slider")
                .build_with_children(layouter, |layouter, _| {
                    let offset = slider_value * 200.0 - 20.0 / 2.0;
                    // 2
                    UIElement::new()
                        .with_sizing_x(Fixed(offset))
                        .build(layouter);
                    // 3
                    UIElement::new()
                        .with_sizing_x(Fixed(20.0))
                        .with_sizing_y(Grow)
                        .with_consume_hot(true)
                        .build(layouter);
                });
            // 4
            UIElement::new()
                .with_sizing_x(Fixed(500.0))
                .with_sizing_y(Fit)
                .with_text(slider_value.to_string())
                .with_font_size(font_size)
                .build(layouter);
        },
    );

    let elements = layouter.elements();

    assert_eq!(elements[1].size[0], 200.0);
    assert_eq!(elements[1].size[1], 50.0);
    assert_eq!(elements[1].pos[0], 0.0);
    assert_eq!(elements[1].pos[1], 0.0);

    assert_eq!(elements[2].size[0], 200.0 * slider_value - 10.0);
    assert_eq!(elements[2].size[1], 0.0);
    assert_eq!(elements[2].pos[0], 0.0);
    assert_eq!(elements[2].pos[1], 0.0);

    assert_eq!(elements[3].size[0], 20.0);
    assert_eq!(elements[3].size[1], 50.0);
    assert_eq!(elements[3].pos[0], 200.0 * slider_value - 10.0);
    assert_eq!(elements[3].pos[1], 0.0);

    assert_eq!(elements[4].size[0], 500.0);
    assert_eq!(elements[4].size[1], line_height.height);
    assert_eq!(elements[4].pos[0], 200.0);
    assert_eq!(elements[4].pos[1], 0.0);
}
