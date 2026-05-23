use dioxus::prelude::*;

use crate::router::Route;
use crate::views::home::ForgotPasswordModal;

/// 忘记密码页面：直接 URL 访问时显示与登录弹窗一致的"重置密码"卡片。
/// 关闭或"返回登录"都会跳转回首页（登录入口）。
#[component]
pub fn ForgotPassword() -> Element {
    let nav = use_navigator();
    let open = use_signal(|| true);

    let go_home = move |_| {
        nav.replace(Route::Home {});
    };

    rsx! {
        div {
            class: "kc-home-page",
            div { class: "kc-home-sky" }
            div { class: "kc-home-grid-overlay" }

            ForgotPasswordModal {
                open,
                onclose: go_home,
                on_switch_to_login: go_home,
            }
        }
    }
}
