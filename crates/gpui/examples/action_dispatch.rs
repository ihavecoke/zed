//! # Action Dispatch Example
//!
//! 这个示例详细展示了 GPUI 中 `on_action` 的工作机制，包括：
//!
//! 1. **焦点路径 (Focus Path)** - Action 只会传播到焦点路径上的元素
//! 2. **key_context** - 不同上下文下相同快捷键可以触发不同的 Action
//! 3. **`cx.propagate()`** - 允许 action 继续传播
//! 4. **`track_focus`** - 必须使用 track_focus 才能接收 action
//! 5. **多窗口场景** - Action 只 dispatch 到活跃窗口
//! 6. **全局 Action** - 使用 `cx.on_action` 注册全局处理器
//!
//! 运行此示例：
//! ```
//! cargo run -p gpui --example action_dispatch
//! ```

use gpui::{
    Action, App, Application, Bounds, Context, FocusHandle, KeyBinding, Render, Rgba, Window,
    WindowBounds, WindowOptions, actions, div, prelude::*, px, rgb, rgba, size,
};
use std::sync::atomic::{AtomicUsize, Ordering};

// 全局窗口计数器
static WINDOW_COUNTER: AtomicUsize = AtomicUsize::new(1);

// 定义多个 Action 用于演示不同场景
actions!(
    action_dispatch,
    [
        // 基础 Action - 用于演示基本的 dispatch
        TestAction,
        // 用于演示 propagate 的 Action
        PropagateAction,
        // 用于演示被拦截的 Action
        CapturedAction,
        // 用于演示在特定层级处理的 Action
        LayerAction,
        // 全局 Action
        GlobalAction,
        // 打开第二个窗口
        OpenSecondWindow,
        // 清空日志
        ClearLogs,
        // 退出
        Quit,
        // key_context 演示：同一个快捷键 "Space" 在不同 context 下触发不同 action
        RootSpaceAction,
        ChildSpaceAction,
        GrandchildSpaceAction,
    ]
);

/// 日志条目，用于显示 action dispatch 的过程
#[derive(Clone)]
struct LogEntry {
    level: String,
    phase: String,
    message: String,
    color: Rgba,
}

/// 主窗口视图
struct MainWindow {
    focus_handle: FocusHandle,
    child_focus_handle: FocusHandle,
    grandchild_focus_handle: FocusHandle,
    logs: Vec<LogEntry>,
    window_id: usize,
}

impl MainWindow {
    fn new(window_id: usize, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let grandchild_focus_handle = cx.focus_handle();
        let child_focus_handle = cx.focus_handle();
        let focus_handle = cx.focus_handle();

        // 默认聚焦到最深层的元素
        window.focus(&grandchild_focus_handle);

        Self {
            focus_handle,
            child_focus_handle,
            grandchild_focus_handle,
            logs: vec![LogEntry {
                level: "System".into(),
                phase: "Init".into(),
                message: format!("窗口 {} 已创建，焦点在 Grandchild 层", window_id),
                color: rgb(0x89b4fa),
            }],
            window_id,
        }
    }

    fn add_log(
        &mut self,
        level: &str,
        phase: &str,
        message: &str,
        color: Rgba,
        cx: &mut Context<Self>,
    ) {
        self.logs.push(LogEntry {
            level: level.to_string(),
            phase: phase.to_string(),
            message: message.to_string(),
            color,
        });
        // 保持最多 20 条日志
        if self.logs.len() > 20 {
            self.logs.remove(0);
        }
        cx.notify();
    }

    fn clear_logs(&mut self, cx: &mut Context<Self>) {
        self.logs.clear();
        self.add_log("System", "Clear", "日志已清空", rgb(0x89b4fa), cx);
    }

    // ========== Root 层的 Action 处理器 ==========

    fn on_test_action(&mut self, _: &TestAction, _window: &mut Window, cx: &mut Context<Self>) {
        self.add_log(
            "Root",
            "Bubble",
            "✅ TestAction 到达 Root 层 (传播结束)",
            rgb(0xf5c2e7),
            cx,
        );
    }

    fn on_propagate_action(
        &mut self,
        _: &PropagateAction,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.add_log(
            "Root",
            "Bubble",
            "✅ PropagateAction 到达 Root 层",
            rgb(0xf5c2e7),
            cx,
        );
    }

    fn on_captured_action(
        &mut self,
        _: &CapturedAction,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.add_log(
            "Root",
            "Bubble",
            "⚠️ CapturedAction 到达 Root 层",
            rgb(0xf5c2e7),
            cx,
        );
    }

    fn on_layer_action(&mut self, _: &LayerAction, _window: &mut Window, cx: &mut Context<Self>) {
        self.add_log(
            "Root",
            "Bubble",
            "✅ LayerAction 到达 Root 层 (传播结束)",
            rgb(0xf5c2e7),
            cx,
        );
    }

    fn on_global_action(&mut self, _: &GlobalAction, _window: &mut Window, cx: &mut Context<Self>) {
        self.add_log(
            "Root",
            "Bubble",
            "📢 GlobalAction 在窗口内被处理，继续传播到全局...",
            rgb(0xf5c2e7),
            cx,
        );
        cx.propagate();
    }

    fn on_open_second_window(
        &mut self,
        _: &OpenSecondWindow,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let new_window_id = WINDOW_COUNTER.fetch_add(1, Ordering::SeqCst) + 1;
        self.add_log(
            "Root",
            "Action",
            &format!("🪟 正在打开窗口 {}...", new_window_id),
            rgb(0x94e2d5),
            cx,
        );

        let bounds = Bounds::centered(None, size(px(900.), px(750.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                focus: true,
                ..Default::default()
            },
            |window, cx| cx.new(|cx| MainWindow::new(new_window_id, window, cx)),
        )
        .ok();
    }

    fn on_quit(&mut self, _: &Quit, _window: &mut Window, cx: &mut Context<Self>) {
        cx.quit();
    }

    fn on_clear_logs(&mut self, _: &ClearLogs, _window: &mut Window, cx: &mut Context<Self>) {
        self.clear_logs(cx);
    }

    // ========== key_context 演示：Space 键在不同层触发不同 Action ==========

    fn on_root_space(&mut self, _: &RootSpaceAction, _window: &mut Window, cx: &mut Context<Self>) {
        self.add_log(
            "Root",
            "KeyContext",
            "🔑 [Space] 在 RootContext 中触发 RootSpaceAction",
            rgb(0xf5c2e7),
            cx,
        );
    }

    fn on_child_space(
        &mut self,
        _: &ChildSpaceAction,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.add_log(
            "Child",
            "KeyContext",
            "🔑 [Space] 在 ChildContext 中触发 ChildSpaceAction",
            rgb(0x94e2d5),
            cx,
        );
    }

    fn on_grandchild_space(
        &mut self,
        _: &GrandchildSpaceAction,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.add_log(
            "Grandchild",
            "KeyContext",
            "🔑 [Space] 在 GrandchildContext 中触发 GrandchildSpaceAction",
            rgb(0xf9e2af),
            cx,
        );
    }
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root_focused = self.focus_handle.is_focused(window);
        let child_focused = self.child_focus_handle.is_focused(window);
        let grandchild_focused = self.grandchild_focus_handle.is_focused(window);

        // 确定当前激活的 key_context
        let current_context = if grandchild_focused {
            "GrandchildContext"
        } else if child_focused {
            "ChildContext"
        } else {
            "RootContext"
        };

        div()
            .id("root")
            .track_focus(&self.focus_handle)
            // ⚠️ key_context 演示：Root 层使用 "RootContext"
            .key_context("RootContext")
            // 注册 Root 层的 action 处理器
            .on_action(cx.listener(Self::on_test_action))
            .on_action(cx.listener(Self::on_propagate_action))
            .on_action(cx.listener(Self::on_captured_action))
            .on_action(cx.listener(Self::on_layer_action))
            .on_action(cx.listener(Self::on_global_action))
            .on_action(cx.listener(Self::on_open_second_window))
            .on_action(cx.listener(Self::on_quit))
            .on_action(cx.listener(Self::on_clear_logs))
            .on_action(cx.listener(Self::on_root_space))
            .size_full()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xcdd6f4))
            .flex()
            .flex_col()
            .p_4()
            .gap_2()
            // 标题栏
            .child(self.render_header())
            // key_context 显示面板
            .child(self.render_key_context_panel(current_context))
            // 说明面板
            .child(render_instructions())
            // 动作按钮面板
            .child(self.render_action_buttons(cx))
            // 主要内容区域
            .child(
                div()
                    .flex()
                    .flex_1()
                    .gap_4()
                    .child(self.render_layer_demo(
                        root_focused,
                        child_focused,
                        grandchild_focused,
                        cx,
                    ))
                    .child(self.render_logs()),
            )
            // 快捷键提示
            .child(render_keybindings())
    }
}

impl MainWindow {
    fn render_header(&self) -> impl IntoElement {
        div()
            .flex()
            .justify_between()
            .items_center()
            .child(
                div()
                    .text_xl()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(0xf5c2e7))
                    .child(format!("🎯 Action Dispatch Demo - 窗口 {}", self.window_id)),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0x6c7086))
                    .child("按快捷键或点击按钮触发 Action"),
            )
    }

    fn render_key_context_panel(&self, current_context: &str) -> impl IntoElement {
        let (context_color, context_desc) = match current_context {
            "GrandchildContext" => (rgb(0xf9e2af), "Space 键将触发 GrandchildSpaceAction"),
            "ChildContext" => (rgb(0x94e2d5), "Space 键将触发 ChildSpaceAction"),
            "RootContext" => (rgb(0xf5c2e7), "Space 键将触发 RootSpaceAction"),
            _ => (rgb(0x6c7086), "未知"),
        };

        div()
            .p_3()
            .rounded_lg()
            .bg(rgba(0xcba6f715))
            .border_1()
            .border_color(rgb(0xcba6f7))
            .flex()
            .gap_4()
            .items_center()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(0xcba6f7))
                            .child("🔑 当前 key_context:"),
                    )
                    .child(
                        div()
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .bg(context_color)
                            .text_color(rgb(0x1e1e2e))
                            .font_weight(gpui::FontWeight::BOLD)
                            .child(current_context.to_string()),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0xa6adc8))
                    .child(context_desc.to_string()),
            )
            .child(
                div()
                    .ml_auto()
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(rgb(0x45475a))
                    .text_color(rgb(0xf9e2af))
                    .text_sm()
                    .child("按 [Space] 键测试"),
            )
    }

    fn render_action_buttons(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .p_3()
            .rounded_lg()
            .bg(rgb(0x313244))
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(0xf9e2af))
                    .mb_2()
                    .child("🎮 触发 Action (点击按钮或按快捷键)"),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        div()
                            .id("btn-test")
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(0x89b4fa))
                            .text_color(rgb(0x1e1e2e))
                            .text_sm()
                            .font_weight(gpui::FontWeight::BOLD)
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(0xa6c8ff)))
                            .active(|s| s.bg(rgb(0x6a9cf0)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.add_log(
                                    "Button",
                                    "Click",
                                    "🖱️ 点击触发 TestAction",
                                    rgb(0x89b4fa),
                                    cx,
                                );
                                window.dispatch_action(TestAction.boxed_clone(), cx);
                            }))
                            .child("[T] TestAction"),
                    )
                    .child(
                        div()
                            .id("btn-propagate")
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(0xa6e3a1))
                            .text_color(rgb(0x1e1e2e))
                            .text_sm()
                            .font_weight(gpui::FontWeight::BOLD)
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(0xb8f0b3)))
                            .active(|s| s.bg(rgb(0x8dd088)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.add_log(
                                    "Button",
                                    "Click",
                                    "🖱️ 点击触发 PropagateAction",
                                    rgb(0xa6e3a1),
                                    cx,
                                );
                                window.dispatch_action(PropagateAction.boxed_clone(), cx);
                            }))
                            .child("[P] PropagateAction"),
                    )
                    .child(
                        div()
                            .id("btn-captured")
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(0xf38ba8))
                            .text_color(rgb(0x1e1e2e))
                            .text_sm()
                            .font_weight(gpui::FontWeight::BOLD)
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(0xf5a0b8)))
                            .active(|s| s.bg(rgb(0xe07090)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.add_log(
                                    "Button",
                                    "Click",
                                    "🖱️ 点击触发 CapturedAction (焦点在Grandchild/Child时会被拦截)",
                                    rgb(0xf38ba8),
                                    cx,
                                );
                                window.dispatch_action(CapturedAction.boxed_clone(), cx);
                            }))
                            .child("[X] CapturedAction"),
                    )
                    .child(
                        div()
                            .id("btn-layer")
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(0xcba6f7))
                            .text_color(rgb(0x1e1e2e))
                            .text_sm()
                            .font_weight(gpui::FontWeight::BOLD)
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(0xd8b8ff)))
                            .active(|s| s.bg(rgb(0xb090e0)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.add_log(
                                    "Button",
                                    "Click",
                                    "🖱️ 点击触发 LayerAction",
                                    rgb(0xcba6f7),
                                    cx,
                                );
                                window.dispatch_action(LayerAction.boxed_clone(), cx);
                            }))
                            .child("[L] LayerAction"),
                    )
                    .child(
                        div()
                            .id("btn-global")
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(0xf9e2af))
                            .text_color(rgb(0x1e1e2e))
                            .text_sm()
                            .font_weight(gpui::FontWeight::BOLD)
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(0xffecc0)))
                            .active(|s| s.bg(rgb(0xe0c890)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.add_log(
                                    "Button",
                                    "Click",
                                    "🖱️ 点击触发 GlobalAction",
                                    rgb(0xf9e2af),
                                    cx,
                                );
                                window.dispatch_action(GlobalAction.boxed_clone(), cx);
                            }))
                            .child("[G] GlobalAction"),
                    )
                    .child(div().w_px().h_8().bg(rgb(0x45475a)))
                    .child(
                        div()
                            .id("btn-new-window")
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(0x94e2d5))
                            .text_color(rgb(0x1e1e2e))
                            .text_sm()
                            .font_weight(gpui::FontWeight::BOLD)
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(0xa8f0e5)))
                            .active(|s| s.bg(rgb(0x70c8b8)))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.on_open_second_window(&OpenSecondWindow, window, cx);
                            }))
                            .child("[N] 新窗口"),
                    )
                    .child(
                        div()
                            .id("btn-clear")
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(0x6c7086))
                            .text_color(rgb(0xcdd6f4))
                            .text_sm()
                            .font_weight(gpui::FontWeight::BOLD)
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(0x7c8096)))
                            .active(|s| s.bg(rgb(0x5c6076)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.clear_logs(cx);
                            }))
                            .child("[C] 清空日志"),
                    ),
            )
    }

    fn render_layer_demo(
        &mut self,
        root_focused: bool,
        child_focused: bool,
        grandchild_focused: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .flex_1()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(0xf9e2af))
                    .child("📦 嵌套层级结构 (点击切换焦点，观察 key_context 变化)"),
            )
            // Root 层 - key_context: RootContext
            .child(
                div()
                    .id("root-layer")
                    .p_3()
                    .rounded_lg()
                    .bg(if root_focused {
                        rgba(0xf5c2e720)
                    } else {
                        rgb(0x313244)
                    })
                    .border_2()
                    .border_color(if root_focused {
                        rgb(0xf5c2e7)
                    } else {
                        rgb(0x45475a)
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, window, cx| {
                        window.focus(&this.focus_handle);
                        this.add_log(
                            "System",
                            "Focus",
                            "🎯 焦点移动到 Root 层 (key_context: RootContext)",
                            rgb(0xf5c2e7),
                            cx,
                        );
                    }))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        div()
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(rgb(0xf5c2e7))
                                            .child("🔷 Root 层"),
                                    )
                                    .child(
                                        div()
                                            .px_2()
                                            .py_px()
                                            .rounded_sm()
                                            .bg(rgb(0xf5c2e7))
                                            .text_color(rgb(0x1e1e2e))
                                            .text_xs()
                                            .child("key_context: RootContext"),
                                    ),
                            )
                            .child(render_focus_badge(root_focused, rgb(0xf5c2e7))),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0xa6adc8))
                            .child("接收所有 Action，[Space] 触发 RootSpaceAction"),
                    )
                    // Child 层 - key_context: ChildContext
                    .child(
                        div()
                            .id("child-layer")
                            .track_focus(&self.child_focus_handle)
                            // ⚠️ key_context 演示：Child 层使用 "ChildContext"
                            .key_context("ChildContext")
                            .mt_3()
                            .p_3()
                            .rounded_lg()
                            .bg(if child_focused {
                                rgba(0x94e2d520)
                            } else {
                                rgb(0x3b3d52)
                            })
                            .border_2()
                            .border_color(if child_focused {
                                rgb(0x94e2d5)
                            } else {
                                rgb(0x45475a)
                            })
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, window, cx| {
                                window.focus(&this.child_focus_handle);
                                this.add_log(
                                    "System",
                                    "Focus",
                                    "🎯 焦点移动到 Child 层 (key_context: ChildContext)",
                                    rgb(0x94e2d5),
                                    cx,
                                );
                            }))
                            // Child 层的 Action 处理器
                            .on_action(cx.listener(|this, _: &TestAction, _, cx| {
                                this.add_log(
                                    "Child",
                                    "Bubble",
                                    "📤 TestAction 经过 Child 层，调用 propagate()...",
                                    rgb(0x94e2d5),
                                    cx,
                                );
                                cx.propagate();
                            }))
                            .on_action(cx.listener(|this, _: &PropagateAction, _, cx| {
                                this.add_log(
                                    "Child",
                                    "Bubble",
                                    "📤 PropagateAction 经过 Child 层...",
                                    rgb(0x94e2d5),
                                    cx,
                                );
                                cx.propagate();
                            }))
                            .on_action(cx.listener(|this, _: &CapturedAction, _, cx| {
                                this.add_log(
                                    "Child",
                                    "Bubble",
                                    "🛑 CapturedAction 在 Child 层被拦截！",
                                    rgb(0xf38ba8),
                                    cx,
                                );
                            }))
                            .on_action(cx.listener(|this, _: &LayerAction, _, cx| {
                                this.add_log(
                                    "Child",
                                    "Bubble",
                                    "📤 LayerAction 经过 Child 层...",
                                    rgb(0x94e2d5),
                                    cx,
                                );
                                cx.propagate();
                            }))
                            .on_action(cx.listener(|this, _: &GlobalAction, _, cx| {
                                this.add_log(
                                    "Child",
                                    "Bubble",
                                    "📤 GlobalAction 经过 Child 层...",
                                    rgb(0x94e2d5),
                                    cx,
                                );
                                cx.propagate();
                            }))
                            .on_action(cx.listener(Self::on_child_space))
                            .child(
                                div()
                                    .flex()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .gap_2()
                                            .items_center()
                                            .child(
                                                div()
                                                    .font_weight(gpui::FontWeight::BOLD)
                                                    .text_color(rgb(0x94e2d5))
                                                    .child("🔶 Child 层"),
                                            )
                                            .child(
                                                div()
                                                    .px_2()
                                                    .py_px()
                                                    .rounded_sm()
                                                    .bg(rgb(0x94e2d5))
                                                    .text_color(rgb(0x1e1e2e))
                                                    .text_xs()
                                                    .child("key_context: ChildContext"),
                                            ),
                                    )
                                    .child(render_focus_badge(child_focused, rgb(0x94e2d5))),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(0xa6adc8))
                                    .child("⚠️ 拦截 CapturedAction，[Space] 触发 ChildSpaceAction"),
                            )
                            // Grandchild 层 - key_context: GrandchildContext
                            .child(
                                div()
                                    .id("grandchild-layer")
                                    .track_focus(&self.grandchild_focus_handle)
                                    // ⚠️ key_context 演示：Grandchild 层使用 "GrandchildContext"
                                    .key_context("GrandchildContext")
                                    .mt_3()
                                    .p_3()
                                    .rounded_lg()
                                    .bg(if grandchild_focused {
                                        rgba(0xf9e2af20)
                                    } else {
                                        rgb(0x414559)
                                    })
                                    .border_2()
                                    .border_color(if grandchild_focused {
                                        rgb(0xf9e2af)
                                    } else {
                                        rgb(0x45475a)
                                    })
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        window.focus(&this.grandchild_focus_handle);
                                        this.add_log(
                                            "System",
                                            "Focus",
                                            "🎯 焦点移动到 Grandchild 层 (key_context: GrandchildContext)",
                                            rgb(0xf9e2af),
                                            cx,
                                        );
                                    }))
                                    // Grandchild 层的 Action 处理器
                                    .on_action(cx.listener(|this, _: &TestAction, _, cx| {
                                        this.add_log(
                                            "Grandchild",
                                            "Bubble",
                                            "🚀 TestAction 从 Grandchild 开始传播...",
                                            rgb(0xf9e2af),
                                            cx,
                                        );
                                        cx.propagate();
                                    }))
                                    .on_action(cx.listener(|this, _: &PropagateAction, _, cx| {
                                        this.add_log(
                                            "Grandchild",
                                            "Bubble",
                                            "🚀 PropagateAction 从 Grandchild 开始...",
                                            rgb(0xf9e2af),
                                            cx,
                                        );
                                        cx.propagate();
                                    }))
                                    .on_action(cx.listener(|this, _: &CapturedAction, _, cx| {
                                        this.add_log(
                                            "Grandchild",
                                            "Bubble",
                                            "🚀 CapturedAction 从 Grandchild 开始...",
                                            rgb(0xf9e2af),
                                            cx,
                                        );
                                        cx.propagate();
                                    }))
                                    .on_action(cx.listener(|this, _: &LayerAction, _, cx| {
                                        this.add_log(
                                            "Grandchild",
                                            "Bubble",
                                            "🚀 LayerAction 从 Grandchild 开始...",
                                            rgb(0xf9e2af),
                                            cx,
                                        );
                                        cx.propagate();
                                    }))
                                    .on_action(cx.listener(|this, _: &GlobalAction, _, cx| {
                                        this.add_log(
                                            "Grandchild",
                                            "Bubble",
                                            "🚀 GlobalAction 从 Grandchild 开始...",
                                            rgb(0xf9e2af),
                                            cx,
                                        );
                                        cx.propagate();
                                    }))
                                    .on_action(cx.listener(Self::on_grandchild_space))
                                    .child(
                                        div()
                                            .flex()
                                            .justify_between()
                                            .child(
                                                div()
                                                    .flex()
                                                    .gap_2()
                                                    .items_center()
                                                    .child(
                                                        div()
                                                            .font_weight(gpui::FontWeight::BOLD)
                                                            .text_color(rgb(0xf9e2af))
                                                            .child("🔸 Grandchild 层"),
                                                    )
                                                    .child(
                                                        div()
                                                            .px_2()
                                                            .py_px()
                                                            .rounded_sm()
                                                            .bg(rgb(0xf9e2af))
                                                            .text_color(rgb(0x1e1e2e))
                                                            .text_xs()
                                                            .child("key_context: GrandchildContext"),
                                                    ),
                                            )
                                            .child(render_focus_badge(
                                                grandchild_focused,
                                                rgb(0xf9e2af),
                                            )),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(rgb(0xa6adc8))
                                            .child("[Space] 触发 GrandchildSpaceAction (默认焦点)"),
                                    ),
                            ),
                    ),
            )
    }

    fn render_logs(&self) -> impl IntoElement {
        div()
            .w(px(420.))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(0x89b4fa))
                            .child("📋 Action 传播日志"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x6c7086))
                            .child(format!("共 {} 条", self.logs.len())),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .p_3()
                    .rounded_lg()
                    .bg(rgb(0x313244))
                    .overflow_hidden()
                    .children(self.logs.iter().rev().take(15).map(|log| {
                        div()
                            .py_1()
                            .border_b_1()
                            .border_color(rgb(0x45475a))
                            .flex()
                            .gap_2()
                            .items_start()
                            .child(
                                div()
                                    .text_xs()
                                    .px_1()
                                    .rounded_sm()
                                    .bg(log.color)
                                    .text_color(rgb(0x1e1e2e))
                                    .min_w(px(75.))
                                    .child(log.level.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .px_1()
                                    .rounded_sm()
                                    .bg(rgb(0x45475a))
                                    .text_color(rgb(0xcdd6f4))
                                    .min_w(px(65.))
                                    .child(log.phase.clone()),
                            )
                            .child(div().text_xs().flex_1().child(log.message.clone()))
                    })),
            )
    }
}

fn render_focus_badge(focused: bool, color: Rgba) -> impl IntoElement {
    if focused {
        div()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(color)
            .text_color(rgb(0x1e1e2e))
            .text_xs()
            .font_weight(gpui::FontWeight::BOLD)
            .child("✓ FOCUSED")
    } else {
        div()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(rgb(0x45475a))
            .text_color(rgb(0x6c7086))
            .text_xs()
            .child("点击聚焦")
    }
}

fn render_instructions() -> impl IntoElement {
    div()
        .p_3()
        .rounded_lg()
        .bg(rgba(0x89b4fa15))
        .border_1()
        .border_color(rgb(0x89b4fa))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(0x89b4fa))
                .child("📌 key_context 机制说明："),
        )
        .child(div().text_sm().mt_1().child(
            "1. 每个层级都有自己的 key_context (RootContext / ChildContext / GrandchildContext)",
        ))
        .child(
            div()
                .text_sm()
                .child("2. 相同的快捷键 [Space] 在不同 context 下触发不同的 Action"),
        )
        .child(
            div()
                .text_sm()
                .child("3. 键盘快捷键绑定时可以指定 context，只有匹配的 context 才会响应"),
        )
        .child(
            div()
                .text_sm()
                .text_color(rgb(0xf9e2af))
                .child("💡 点击不同层级切换焦点，然后按 [Space] 观察不同的 Action 被触发"),
        )
}

fn render_keybindings() -> impl IntoElement {
    div()
        .p_2()
        .rounded_lg()
        .bg(rgb(0x313244))
        .flex()
        .flex_wrap()
        .gap_x_4()
        .gap_y_1()
        .child(render_key("Space", "Context-specific Action"))
        .child(render_key("T", "TestAction"))
        .child(render_key("P", "PropagateAction"))
        .child(render_key("X", "CapturedAction"))
        .child(render_key("L", "LayerAction"))
        .child(render_key("G", "GlobalAction"))
        .child(render_key("N", "新窗口"))
        .child(render_key("C", "清空日志"))
        .child(render_key("Cmd+Q", "退出"))
}

fn render_key(key: &str, name: &str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_1()
        .child(
            div()
                .px_1()
                .rounded_sm()
                .bg(rgb(0x45475a))
                .text_color(rgb(0xf9e2af))
                .font_weight(gpui::FontWeight::BOLD)
                .text_xs()
                .child(key.to_string()),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(0x6c7086))
                .child(name.to_string()),
        )
}

fn main() {
    Application::new().run(|cx: &mut App| {
        // 绑定快捷键 - 通用 Action（在所有 context 中可用）
        cx.bind_keys([
            // 这些 action 在 RootContext 下可用（会向上查找匹配的 context）
            KeyBinding::new("t", TestAction, Some("RootContext")),
            KeyBinding::new("p", PropagateAction, Some("RootContext")),
            KeyBinding::new("x", CapturedAction, Some("RootContext")),
            KeyBinding::new("l", LayerAction, Some("RootContext")),
            KeyBinding::new("g", GlobalAction, Some("RootContext")),
            KeyBinding::new("n", OpenSecondWindow, Some("RootContext")),
            KeyBinding::new("c", ClearLogs, Some("RootContext")),
            KeyBinding::new("cmd-q", Quit, None),
        ]);

        // ⚠️ key_context 演示：同一个快捷键 [Space] 在不同 context 下绑定不同的 Action
        cx.bind_keys([
            // Space 在 GrandchildContext 下触发 GrandchildSpaceAction
            KeyBinding::new("space", GrandchildSpaceAction, Some("GrandchildContext")),
            // Space 在 ChildContext 下触发 ChildSpaceAction
            KeyBinding::new("space", ChildSpaceAction, Some("ChildContext")),
            // Space 在 RootContext 下触发 RootSpaceAction
            KeyBinding::new("space", RootSpaceAction, Some("RootContext")),
        ]);

        // 注册全局 Action 处理器
        cx.on_action(|_: &GlobalAction, cx| {
            println!("🌍 [Global Handler] GlobalAction 到达全局处理器!");

            if let Some(window) = cx.active_window() {
                window
                    .update(cx, |_, _, cx| {
                        cx.defer(|cx| {
                            if let Some(window) = cx.active_window() {
                                window
                                    .update(cx, |root, _, cx| {
                                        if let Ok(view) = root.downcast::<MainWindow>() {
                                            view.update(cx, |view, cx| {
                                                view.add_log(
                                                    "Global",
                                                    "Handler",
                                                    "🌍 GlobalAction 到达全局处理器!",
                                                    rgb(0xcba6f7),
                                                    cx,
                                                );
                                            });
                                        }
                                    })
                                    .ok();
                            }
                        });
                    })
                    .ok();
            }
        });

        // 打开主窗口
        let bounds = Bounds::centered(None, size(px(1000.), px(800.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                focus: true,
                ..Default::default()
            },
            |window, cx| cx.new(|cx| MainWindow::new(1, window, cx)),
        )
        .unwrap();

        cx.activate(true);
    });
}
