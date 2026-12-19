use ardia_theme::tokens::{TypeSize, space};
use gpui::{
    AnyElement, IntoElement, ObjectFit, ParentElement, SharedString, Styled, div, img, prelude::*,
};

use crate::host_data::{ExtensionInstallView, ExtensionList};
use crate::msg::Msg;
use crate::primitives::a11y::{Accessible, Role};
use crate::primitives::controls::{ButtonKind, Checkbox, PushButton};
use crate::primitives::list::ListRow;
use crate::primitives::sheets::{Dialog, dialog_actions, dialog_title};
use crate::primitives::tokens::SheetSize;
use crate::scale::px;
use crate::window::chrome::Chrome;

pub const EXTENSION_ICON: f32 = 36.0;
pub const PERMISSIONS_MAX_HEIGHT: f32 = 180.0;
pub const PIN_LIST_MAX_HEIGHT: f32 = 300.0;
pub const NO_PERMISSIONS: &str = "This extension requires no special permissions.";
pub const PIN_SUBTITLE: &str = "Pinned extensions appear in the toolbar, next to the address.";

pub fn install_dialog(c: &Chrome, install: &ExtensionInstallView) -> AnyElement {
    let p = c.p;
    let cancel = Msg::ResolveInstall {
        request: install.request_id.clone(),
        accepted: false,
    };
    let accept = Msg::ResolveInstall {
        request: install.request_id.clone(),
        accepted: true,
    };
    let glyph = install.icon.clone().map(|icon| {
        img(icon)
            .size(px(EXTENSION_ICON))
            .flex_none()
            .object_fit(ObjectFit::Contain)
            .into_any_element()
    });
    let mut body = vec![dialog_title(install.title(), None, glyph, p).into_any_element()];
    if install.permissions.is_empty() {
        body.push(
            div()
                .mt(px(space::XL))
                .text_size(px(TypeSize::Body.points()))
                .text_color(p.text_secondary)
                .child(NO_PERMISSIONS)
                .into_any_element(),
        );
    } else {
        body.push(
            div()
                .mt(px(space::XL))
                .mb(px(space::S))
                .text_size(px(TypeSize::Body.points()))
                .child(crate::i18n::t("It can:"))
                .into_any_element(),
        );
        body.push(
            div()
                .id("install-permissions")
                .debug_selector(|| "install-permissions".into())
                .min_h_0()
                .max_h(px(PERMISSIONS_MAX_HEIGHT))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .children(install.permissions.iter().map(|warning| {
                    div()
                        .flex_none()
                        .mb(px(space::XS))
                        .flex()
                        .gap(px(space::M))
                        .text_size(px(TypeSize::Body.points()))
                        .text_color(p.text_secondary)
                        .child("•")
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(SharedString::from(warning.clone())),
                        )
                }))
                .into_any_element(),
        );
    }
    Dialog::sheet("extension-install", SheetSize::S, p)
        .selector("extension-install")
        .on_dismiss(c.emit.dismiss(cancel.clone()))
        .children(body)
        .child(dialog_actions(
            None,
            None,
            [
                PushButton::new("install-cancel", "Cancel", p)
                    .selector("install-cancel")
                    .on_click(c.emit.click(cancel))
                    .into_any_element(),
                PushButton::new("install-accept", install.action(), p)
                    .selector("install-accept")
                    .kind(ButtonKind::Primary)
                    .on_click(c.emit.click(accept))
                    .into_any_element(),
            ],
            p,
        ))
        .into_any_element()
}

pub fn pin_dialog(c: &Chrome, list: &ExtensionList) -> AnyElement {
    let p = c.p;
    let enabled = list.menu();
    let mut body =
        vec![dialog_title("Pin Extensions", Some(PIN_SUBTITLE.into()), None, p).into_any_element()];
    if enabled.is_empty() {
        body.push(
            div()
                .mt(px(space::L))
                .child(crate::primitives::list::group_box(p).child(
                    crate::primitives::list::empty_line("No extensions are turned on.", p),
                ))
                .into_any_element(),
        );
    } else {
        let count = enabled.len();
        body.push(
            div()
                .id("pin-list")
                .debug_selector(|| "pin-list".into())
                .min_h_0()
                .mt(px(space::L))
                .max_h(px(PIN_LIST_MAX_HEIGHT))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .children(enabled.into_iter().enumerate().map(|(index, item)| {
                    let toggle = Msg::PinExtension {
                        extension: item.id.clone(),
                        pinned: !item.pinned,
                    };
                    let key = item.id.clone();
                    ListRow::new(SharedString::from(format!("pin-row:{}", item.id)), p)
                        .in_sheet(index == 0, index + 1 == count)
                        .a11y_raw(Role::CheckBox, SharedString::from(item.name.clone()))
                        .a11y_toggled(item.pinned)
                        .debug_selector(move || format!("pin-row:{key}"))
                        .padding(space::L, space::M)
                        .flex_none()
                        .gap(px(space::ML))
                        .cursor_pointer()
                        .on_click(c.emit.click(toggle.clone()))
                        .child(
                            Checkbox::new(
                                SharedString::from(format!("pin-box:{}", item.id)),
                                item.pinned,
                                "",
                                p,
                            )
                            .on_toggle({
                                let emit = c.emit.clone();
                                move |_, window, cx| {
                                    cx.stop_propagation();
                                    emit.send(toggle.clone(), window, cx)
                                }
                            }),
                        )
                        .children(item.icon.clone().map(|icon| {
                            img(icon)
                                .size(px(16.))
                                .flex_none()
                                .object_fit(ObjectFit::Contain)
                        }))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(px(TypeSize::Body.points()))
                                .child(SharedString::from(item.name.clone())),
                        )
                }))
                .into_any_element(),
        );
    }
    Dialog::sheet("pin-extensions", SheetSize::S, p)
        .selector("pin-extensions")
        .on_dismiss(c.emit.dismiss(Msg::PinDialog(false)))
        .children(body)
        .child(dialog_actions(
            None,
            None,
            [PushButton::new("pin-done", "Done", p)
                .selector("pin-done")
                .kind(ButtonKind::Primary)
                .on_click(c.emit.click(Msg::PinDialog(false)))
                .into_any_element()],
            p,
        ))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn install_requires_explicit_approval(cx: &mut gpui::TestAppContext) {
        use crate::mock::HostCall;
        let browser = crate::tests::support::Browser::open(cx);
        for (request, accepted) in [("cancel", false), ("allow", true)] {
            browser.host.set_extension_install(
                browser.window.clone(),
                ExtensionInstallView {
                    request_id: request.into(),
                    name: "Reader".into(),
                    kind: "permissions".into(),
                    icon: None,
                    permissions: vec!["Read browsing history".into(); 30],
                },
            );
            browser.redraw(cx);
            assert!(
                browser.drawn(cx, "install-permissions").size.height <= px(PERMISSIONS_MAX_HEIGHT)
            );
            browser.keys(cx, "enter");
            assert!(browser.bounds(cx, "extension-install").is_some());
            if accepted {
                browser.click(cx, "install-accept");
            } else {
                browser.keys(cx, "escape");
            }
            assert!(browser.bounds(cx, "extension-install").is_none());
            assert_eq!(
                browser
                    .host
                    .take_calls()
                    .into_iter()
                    .filter_map(|call| match call {
                        HostCall::ResolveInstall(id, decision) => Some((id, decision)),
                        _ => None,
                    })
                    .collect::<Vec<_>>(),
                vec![(request.to_owned(), accepted)]
            );
        }
    }

    #[gpui::test]
    fn pin_dialog_closes_on_escape_and_done(cx: &mut gpui::TestAppContext) {
        use crate::host::{ExtensionCommand, UiHost};
        let browser = crate::tests::support::Browser::open(cx);
        for escape in [true, false] {
            browser
                .host
                .extension_command(ExtensionCommand::SetPinDialog {
                    window: browser.window.clone(),
                    open: true,
                });
            browser.redraw(cx);
            assert!(browser.bounds(cx, "pin-extensions").is_some());
            if escape {
                browser.keys(cx, "escape");
            } else {
                browser.click(cx, "pin-done");
            }
            assert!(!browser.host.pin_dialog_open(&browser.window));
        }
    }

    #[test]
    fn install_prompts_use_the_old_titles() {
        let mut install = ExtensionInstallView {
            request_id: "r".into(),
            name: "Dark Reader".into(),
            kind: String::new(),
            icon: None,
            permissions: Vec::new(),
        };
        assert_eq!(install.title(), "Add “Dark Reader”?");
        assert_eq!(install.action(), "Add Extension");
        install.kind = "re-enable".into();
        assert_eq!(install.title(), "Turn “Dark Reader” back on?");
        assert_eq!(install.action(), "Turn On");
        install.kind = "permissions".into();
        assert_eq!(install.title(), "“Dark Reader” needs new permissions");
        assert_eq!(install.action(), "Allow");
    }
}
