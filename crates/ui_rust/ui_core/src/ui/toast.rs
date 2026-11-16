//! App-wide toast notifications. The `Signal<Vec<Toast>>` context is provided
//! by `init_app_contexts`; `ToastHost` renders the stack (added in `UiApp`).

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use std::sync::atomic::{AtomicU64, Ordering};

const TOAST_DURATION_MS: u32 = 3000;
const TOAST_CONTAINER_CLASS: &str =
    "fixed bottom-4 right-4 z-50 flex flex-col gap-2 pointer-events-none";

#[derive(Clone, Copy, PartialEq)]
pub enum ToastKind {
    Success,
    Error,
}

#[derive(Clone, PartialEq)]
pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub message: String,
}

static NEXT_TOAST_ID: AtomicU64 = AtomicU64::new(1);

/// Pushes a toast and schedules its auto-dismiss.
pub fn push_toast(mut toasts: Signal<Vec<Toast>>, kind: ToastKind, message: String) {
    let id = NEXT_TOAST_ID.fetch_add(1, Ordering::Relaxed);
    toasts.write().push(Toast { id, kind, message });

    let mut stack = toasts;
    spawn(async move {
        TimeoutFuture::new(TOAST_DURATION_MS).await;
        stack.write().retain(|toast| toast.id != id);
    });
}

fn toast_style(kind: ToastKind) -> (&'static str, &'static str) {
    match kind {
        ToastKind::Success => ("bg-green-600", "M5 13l4 4L19 7"),
        ToastKind::Error => ("bg-red-600", "M6 18L18 6M6 6l12 12"),
    }
}

#[component]
pub fn ToastHost(mut toasts: Signal<Vec<Toast>>) -> Element {
    let items = toasts.read().clone();

    rsx! {
        div {
            class: TOAST_CONTAINER_CLASS,

            for toast in items {
                div {
                    key: "{toast.id}",
                    class: format!("pointer-events-auto flex items-center gap-2 px-4 py-3 rounded-md shadow-lg text-white text-sm {}", toast_style(toast.kind).0),

                    svg {
                        class: "w-4 h-4 flex-shrink-0",
                        fill: "none",
                        view_box: "0 0 24 24",
                        stroke: "currentColor",
                        "stroke-width": 2,

                        path {
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            d: toast_style(toast.kind).1
                        }
                    }

                    span { "{toast.message}" }

                    button {
                        r#type: "button",
                        class: "ml-2 opacity-70 hover:opacity-100",
                        onclick: move |_| {
                            toasts.write().retain(|t| t.id != toast.id);
                        },
                        "×"
                    }
                }
            }
        }
    }
}
