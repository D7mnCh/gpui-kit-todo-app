use gpui_kit::{
    AppContext, Bounds, BoxShadow, Entity, Hsla, InteractiveElement, IntoElement, ParentElement,
    Pixels, Render, Rgba, ScrollHandle, SharedString, StatefulInteractiveElement, Styled,
    Subscription, TitlebarOptions, Window, WindowBounds, WindowOptions,
    assets::Assets,
    base::{
        self, CheckboxIndicator, CheckboxState, Input, Scrollbar, StyledExt, h_flex,
        input::{InputEvent, InputState},
        v_flex,
    },
    component::{
        Icon, IconName,
        button::{Button, ButtonCustomVariant, ButtonVariants},
        label::Label,
    },
    div, green, linear_color_stop, linear_gradient, point,
    prelude::{Context, FluentBuilder},
    px, relative, rems, rgb, size,
};

// SIZES
const WINDOW_WIDTH: f32 = 600.;
const WINDOW_HEIGHT: f32 = 500.;
const TODO_ITEM_WIDTH_AS_FRACTION: f32 = 0.97;
const FADE_OVERLAY_HEIGHT: f32 = 6.;
const SPACE_BTW_TODO_TITLE_IN_REMS: f32 = 1.5;
const CHECKBOX_SIZE: f32 = 18.;
const CHECKBOX_CHECK_ICON_SIZE: f32 = CHECKBOX_SIZE - 2.;

// COLORS
const TEXT_COLOR: u32 = 0xC0CAF5;
const APP_BACKGROUND_COLOR: u32 = 0x0B1220;
const ROOT_CONTAINER_BACKGROUND_COLOR: u32 = 0x17243A;
const ROOT_CONTAINER_BORDER_COLOR: u32 = 0x334155;
const ROOT_CONTAINER_SHADOW_COLOR: u32 = 0x000000;
const INPUT_BACKGROUND_COLOR: u32 = 0x113C2E;
const TODO_LIST_FADE_OVERLAY_COLOR: u32 = ROOT_CONTAINER_BACKGROUND_COLOR;
const SCROLLBAR_COLOR: u32 = TEXT_COLOR;
const TODO_ITEM_BACKGROUND_COLOR: u32 = 0x334155;
const TODO_ITEM_BORDER_COLOR: u32 = 0x243247;
const CHECKBOX_BACKGROUND_ON_CHECK_COLOR: u32 = 0x3B82F6;
const CHECKBOX_CHECK_ICON_COLOR: u32 = 0xffffff;
const CHECKBOX_BACKGROUND_ON_UNCHECK_COLOR: u32 = 0x243247;
const CHECKBOX_BORDER_COLOR: u32 = 0x60A5FA;
const REMOVE_TODO_BUTTON_BACKGROUND_COLOR: u32 = 0x3B82F6;
const REMOVE_TODO_BUTTON_ON_HOVER_BACKGROUND_COLOR: u32 = 0x3B82F6;
const REMOVE_TODO_BUTTON_ON_ACTIVE_BACKGROUND_COLOR: u32 = 0x3B82F6;

struct Todo {
    id: usize,
    title: String,
    completed: bool,
}

struct TodoApp {
    input: Entity<InputState>,
    todos: Vec<Todo>,
    // ScrollHandle needed when want to customize the position of the scrolling of an element
    todo_list_scroll_handle: ScrollHandle,
    next_todo_id: usize,
    // NOTE don't know what this is
    _subscription: Vec<Subscription>,
}

impl TodoApp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Enter new task"));
        let _subscription = vec![
            cx.subscribe_in(&input, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.add_todo(window, cx);
                }
            }),
        ];

        let todos = vec![
            Todo {
                id: 0,
                title: String::from("1"),
                completed: false,
            },
            Todo {
                id: 1,
                title: String::from("2"),
                completed: false,
            },
            Todo {
                id: 2,
                title: String::from("3"),
                completed: false,
            },
            Todo {
                id: 3,
                title: String::from("4"),
                completed: false,
            },
            Todo {
                id: 4,
                title: String::from("5"),
                completed: false,
            },
            Todo {
                id: 5,
                title: String::from(
                    " Large text is formatted text with a font size much bigger than normal so it’s easier for people with low vision to read, typically at least 18 points (about 24px on the web). Large-text formats can also include other changes to improve readability, and web standards define large text as 18pt. ",
                ),
                completed: false,
            },
        ];

        Self {
            next_todo_id: todos.len(),
            input,
            todos,
            todo_list_scroll_handle: ScrollHandle::new(),
            _subscription,
        }
    }

    fn add_todo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title: String = self.input.read(cx).value().into();
        if title.is_empty() {
            return;
        }

        self.todos.push(Todo {
            id: self.next_todo_id,
            title,
            completed: false,
        });
        self.next_todo_id += 1;

        self.input.update(cx, |input, cx| input.clean(window, cx));
        cx.notify();
    }

    fn toggle_completion(&mut self, todo_id: usize, cx: &mut Context<Self>) {
        // was indexing by id to get todo, this is not correct cuz if the id=10,
        // and todos.len() = 1, i get out of bound. should get todo by using id
        // to "search"(not using it to index). So there's a deference between id and index
        let Some(todo) = self.todos.iter_mut().find(|todo| todo.id == todo_id) else {
            return;
        };
        todo.completed.toggle();
        cx.notify();
    }
    fn remove_todo(&mut self, todo_id: usize, cx: &mut Context<Self>) {
        if !self.todos.is_empty() {
            let Some(todo_indx) = self.todos.iter_mut().position(|todo| todo.id == todo_id) else {
                return;
            };
            let _ = self.todos.remove(todo_indx);
            cx.notify();
        }
    }
}

impl Render for TodoApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(APP_BACKGROUND_COLOR));

        // container == properties
        let root_container_shadow = vec![BoxShadow {
            color: rgb(ROOT_CONTAINER_SHADOW_COLOR).into(),
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(5.0),
            spread_radius: px(3.0),
            inset: false,
        }];
        let root_container = div()
            .shadow(root_container_shadow)
            .v_flex()
            .w_2_3()
            .h_4_5()
            .bg(rgb(ROOT_CONTAINER_BACKGROUND_COLOR))
            .border_1()
            .border_color(rgb(ROOT_CONTAINER_BORDER_COLOR))
            .rounded_md()
            .gap_3()
            .p_2();

        let header = div().child(
            Label::new("Tasks")
                .text_color(green())
                .text_center()
                .text_xl(),
        );

        let tasks_finished: usize = self.todos.iter().filter(|todo| todo.completed).count();
        let tasks_remaining: usize = self.todos.len() - tasks_finished;
        let tasks_info_header = div().child(
            Label::new(format!(
                "tasks remaining: {tasks_remaining} | tasks finished: {tasks_finished}"
            ))
            .text_color(rgb(TEXT_COLOR)),
        );

        let input_container = div()
            .w_full()
            .bg(rgb(INPUT_BACKGROUND_COLOR))
            .text_color(rgb(TEXT_COLOR))
            .rounded_md()
            .p_1();

        // opacity dynamicllay change if enters a certain range before start/end of todo-item's edge that gradually
        // decrease/increase. using (Value - min) / (max - min) equation to convert value to interval of 0. and 1.
        // . We will using clamp.
        // if distance > FADE_OVERLAY_HEIGHT means result > 1., in that case opacity be 1. .
        let fade_opacity =
            |distance: Pixels| (distance.as_f32() / FADE_OVERLAY_HEIGHT).clamp(0., 1.);
        let scroll_max_offset_y = self.todo_list_scroll_handle.max_offset().y;
        let scroll_current_offset_y = -self.todo_list_scroll_handle.offset().y; // positive
        let top_fade_overlay_opacity = fade_opacity(scroll_current_offset_y);
        let bottom_fade_overlay_opacity =
            fade_opacity(scroll_max_offset_y - scroll_current_offset_y);
        let fade_overlay_top = div()
            .absolute()
            .top_0()
            .w(relative(TODO_ITEM_WIDTH_AS_FRACTION))
            .h(px(FADE_OVERLAY_HEIGHT))
            .opacity(top_fade_overlay_opacity)
            .bg(linear_gradient(
                0., // fade begin from top
                linear_color_stop(
                    // NOTE don't know why the need of this qualified syntax, i think it can detect the type from the context
                    <Rgba as Into<Hsla>>::into(rgb(TODO_LIST_FADE_OVERLAY_COLOR)).opacity(0.0),
                    0.0,
                ),
                linear_color_stop(
                    <Rgba as Into<Hsla>>::into(rgb(TODO_LIST_FADE_OVERLAY_COLOR)),
                    1.0,
                ),
            ));
        let fade_overlay_bottom = div()
            .absolute()
            .bottom_0()
            .w(relative(TODO_ITEM_WIDTH_AS_FRACTION))
            .h(px(FADE_OVERLAY_HEIGHT))
            .opacity(bottom_fade_overlay_opacity)
            .bg(linear_gradient(
                // fade begin from top, but start at full capacity from the beginning and dencreasing all the way down
                0.0,
                linear_color_stop(
                    <Rgba as Into<Hsla>>::into(rgb(TODO_LIST_FADE_OVERLAY_COLOR)).opacity(0.0),
                    1.0,
                ),
                linear_color_stop(
                    <Rgba as Into<Hsla>>::into(rgb(TODO_LIST_FADE_OVERLAY_COLOR)),
                    0.0,
                ),
            ));
        let scrollbar = div()
            .w_4()
            .absolute()
            .top_0()
            .bottom_0()
            .right_neg_1()
            // BUG while scrolling, can focus on remove button
            .child(
                Scrollbar::vertical(&self.todo_list_scroll_handle)
                    // needed to force div() layout over a new custom one from the api
                    .viewport_from_layout()
                    .styles(|styles| {
                        styles.thumb(|style| {
                            style.bg(<Rgba as Into<Hsla>>::into(rgb(SCROLLBAR_COLOR).into()))
                        })
                    }),
            );
        let todo_list = v_flex()
            .gap_1()
            .id("todo-list")
            .size_full()
            .track_scroll(&self.todo_list_scroll_handle)
            .overflow_y_scroll()
            .w(relative(TODO_ITEM_WIDTH_AS_FRACTION))
            .children(self.todos.iter().map(|todo| {
                // u get error if pass a non static value, get error cuz of todo which is borrowed but not static
                let id = todo.id;

                let checkbox_state = if todo.completed {
                    CheckboxState::Checked
                } else {
                    CheckboxState::Unchecked
                };
                let checkbox_bg = if todo.completed {
                    rgb(CHECKBOX_BACKGROUND_ON_CHECK_COLOR)
                } else {
                    rgb(CHECKBOX_BACKGROUND_ON_UNCHECK_COLOR)
                };
                let custom_checkbox = base::Checkbox::new(("toggle-todo-complete", id))
                    .checked(todo.completed)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.toggle_completion(id, cx);
                    }))
                    .child(
                        CheckboxIndicator::new()
                            .state(checkbox_state)
                            .size(px(CHECKBOX_SIZE))
                            .border_1()
                            // why don't have rounded_1/2/3/..() as api ?
                            .rounded(px(4.))
                            .border_color(rgb(CHECKBOX_BORDER_COLOR))
                            .bg(checkbox_bg)
                            .when(todo.completed, |this| {
                                this.child(
                                    Icon::new(IconName::Check)
                                        .size(px(CHECKBOX_CHECK_ICON_SIZE))
                                        .text_color(rgb(CHECKBOX_CHECK_ICON_COLOR)),
                                )
                            }),
                    );
                let custom_button = ButtonCustomVariant::new(cx)
                    .color(rgb(REMOVE_TODO_BUTTON_BACKGROUND_COLOR).into())
                    .foreground(rgb(TEXT_COLOR).into())
                    .hover(rgb(REMOVE_TODO_BUTTON_ON_HOVER_BACKGROUND_COLOR).into())
                    .active(rgb(REMOVE_TODO_BUTTON_ON_ACTIVE_BACKGROUND_COLOR).into());

                h_flex()
                    .border_1()
                    .border_color(rgb(TODO_ITEM_BACKGROUND_COLOR))
                    .rounded_md()
                    .bg(rgb(TODO_ITEM_BORDER_COLOR))
                    .p_3()
                    .gap_3()
                    .child(custom_checkbox)
                    .child(
                        Label::new(todo.title.clone())
                            // fill available width
                            .flex_1()
                            // giving a size == line wrapping, without it, label width keep
                            // growing based on text length. we chose to give min 0 size just to
                            // let label to be a text wrappable
                            .text_color(rgb(TEXT_COLOR))
                            .min_w_0()
                            .line_height(rems(SPACE_BTW_TODO_TITLE_IN_REMS)),
                    )
                    .child(
                        Button::new(("remove-todo", id))
                            .label("remove")
                            .custom(custom_button)
                            .on_click(cx.listener(move |this, _, _, cx| this.remove_todo(id, cx))),
                    )
            }));
        let todo_list_container = div()
            .size_full()
            .flex_1()
            .min_h_0()
            .child(todo_list)
            .child(fade_overlay_top)
            .child(fade_overlay_bottom)
            .child(scrollbar);

        root.child(
            root_container.children([
                header.into_any_element(),
                input_container
                    .child(Input::new(&self.input))
                    .into_any_element(),
                tasks_info_header.into_any_element(),
                todo_list_container.into_any_element(),
            ]),
        )
    }
}

fn main() {
    gpui_kit::application().with_assets(Assets).run(|cx| {
        gpui_kit::init(cx);

        let bound = Bounds::centered(None, size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)), cx);
        let title_bar_options = Some(TitlebarOptions {
            title: Some(SharedString::new("Todo")),
            ..Default::default()
        });
        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bound)),
            titlebar: title_bar_options,
            ..Default::default()
        };

        cx.open_window(window_options, |window, cx| {
            cx.new(|cx| TodoApp::new(window, cx))
        })
        .expect("Failed to open window");
    });
}
