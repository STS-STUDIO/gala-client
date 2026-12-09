use freya::prelude::*;
use oneclient_polyplus::gala_account::{
    self, NEXGEMS_TIERS, NexGemsTier, create_paynow_checkout, refresh_me,
};

use crate::components::{
    AssetImage, Button, Icon, IconType, OverlayPopup, Spinner, popup_surface, use_popup_intro,
};
use crate::hooks::{use_dispatch, use_nexgems_modal_open};
use crate::theme::{colors, rounded, text_size};
use crate::ui::border_all_color;

const STORE_WEBSITE_URL: &str = "https://galaclient.com/store";

#[derive(Clone, PartialEq, Default)]
enum CheckoutState {
    #[default]
    Idle,
    Creating {
        tier_title: String,
        tier_amount: u64,
        tier_price: String,
    },
    WaitingPayment {
        tier_title: String,
        tier_amount: u64,
        tier_price: String,
        checkout_url: String,
        initial_balance: i64,
    },
    Completed {
        new_balance: i64,
    },
    Error(String),
}

#[derive(Clone, PartialEq)]
struct PendingCheckoutRequest {
    nonce: u64,
    slug: String,
    title: String,
    amount: u64,
    price: String,
    initial_balance: i64,
}

fn spawn_in_app_checkout(url: &str) -> Option<std::process::Child> {
    #[cfg(target_os = "macos")]
    {
        let mut candidates = Vec::new();
        if let Ok(exe) = std::env::current_exe()
            && let Some(dir) = exe.parent()
        {
            candidates.push(dir.join("gala-checkout-webview"));
        }
        if let Ok(dir) = oneclient_common::paths::data_dir() {
            candidates.push(dir.join("bin/gala-checkout-webview"));
        }
        if let Ok(home) = std::env::var("HOME") {
            candidates.push(
                std::path::PathBuf::from(home)
                    .join("Library/Application Support/GalaClient/One/bin/gala-checkout-webview"),
            );
        }
        for bin in candidates {
            if bin.is_file() {
                match std::process::Command::new(&bin).arg(url).spawn() {
                    Ok(child) => {
                        tracing::info!(bin = %bin.display(), "launched gala-checkout-webview");
                        return Some(child);
                    }
                    Err(err) => {
                        tracing::warn!(bin = %bin.display(), %err, "failed to launch gala-checkout-webview");
                    }
                }
            }
        }
    }
    tracing::info!("falling back to external browser for PayNow checkout");
    let _ = open::that(url);
    None
}

fn kill_checkout_child(slot: &std::sync::Arc<std::sync::Mutex<Option<std::process::Child>>>) {
    if let Ok(mut guard) = slot.lock()
        && let Some(mut child) = guard.take()
    {
        let _ = child.kill();
        let _ = child.wait();
    }
}

fn poll_checkout_child_exited(
    slot: &std::sync::Arc<std::sync::Mutex<Option<std::process::Child>>>,
) -> bool {
    if let Ok(mut guard) = slot.lock()
        && let Some(child) = guard.as_mut()
    {
        match child.try_wait() {
            Ok(Some(_)) | Err(_) => {
                *guard = None;
                return true;
            }
            Ok(None) => return false,
        }
    }
    false
}

#[derive(PartialEq)]
pub struct NexGemsModalOverlay;

impl Component for NexGemsModalOverlay {
    fn render(&self) -> impl IntoElement {
        let open = use_nexgems_modal_open();
        let dispatch = use_dispatch();
        let mut checkout_state = use_state(CheckoutState::default);
        let mut pending_req = use_state(|| Option::<PendingCheckoutRequest>::None);
        let mut req_seq = use_state(|| 0u64);
        let balance = use_state(|| gala_account::load().map_or(0i64, |s| s.nexgems));
        let webview_child = use_hook(|| {
            std::sync::Arc::new(std::sync::Mutex::new(Option::<std::process::Child>::None))
        });
        let intro = use_popup_intro();
        let account = gala_account::load();
        let is_signed_in = account.is_some();
        let gala_username = account
            .as_ref()
            .map(|a| a.gala_username.clone())
            .unwrap_or_default();

        // Spawn from NexGemsModalOverlay's persistent scope so unmounting tier cards
        // when switching to the checkout screen never cancels the in-flight request.
        let trigger_req = pending_req.read().clone();
        use_side_effect_with_deps(&open, move |is_open| {
            if !*is_open {
                return;
            }
            let mut balance = balance;
            spawn(async move {
                if let Some(updated) = tokio::spawn(async { refresh_me().await })
                    .await
                    .ok()
                    .and_then(|r| r.ok())
                    .flatten()
                {
                    if let Some(mut bal) = balance.try_write() {
                        *bal = updated.nexgems;
                    }
                }
            });
        });
        let effect_child = webview_child.clone();
        let dispatch_effect = dispatch.clone();
        use_side_effect_with_deps(&trigger_req, move |req_opt| {
            let Some(req) = req_opt.clone() else {
                return;
            };
            let mut checkout_state = checkout_state;
            let mut pending_req = pending_req;
            let mut req_seq = req_seq;
            let mut balance = balance;
            let child_slot = effect_child.clone();
            let dispatch_done = dispatch_effect.clone();
            let nonce = req.nonce;
            spawn(async move {
                tracing::info!(slug = %req.slug, amount = req.amount, "starting PayNow checkout session");
                let slug = req.slug.clone();
                let checkout_res = tokio::spawn(async move {
                    create_paynow_checkout(&slug).await
                })
                .await
                .map_err(|e| e.to_string())
                .and_then(|r| r);

                if *req_seq.peek() != nonce {
                    return;
                }

                match checkout_res {
                    Ok(url) => {
                        tracing::info!(slug = %req.slug, "PayNow checkout URL created");
                        kill_checkout_child(&child_slot);
                        let spawned = spawn_in_app_checkout(&url);
                        let tracks_window = spawned.is_some();
                        if let Ok(mut guard) = child_slot.lock() {
                            *guard = spawned;
                        }
                        if let Some(mut st) = checkout_state.try_write() {
                            *st = CheckoutState::WaitingPayment {
                                tier_title: req.title.clone(),
                                tier_amount: req.amount,
                                tier_price: req.price.clone(),
                                checkout_url: url,
                                initial_balance: req.initial_balance,
                            };
                        }
                        for step in 0..360u32 {
                            let _ = tokio::spawn(async {
                                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                            })
                            .await;
                            if *req_seq.peek() != nonce {
                                kill_checkout_child(&child_slot);
                                return;
                            }
                            if !matches!(&*checkout_state.peek(), CheckoutState::WaitingPayment { .. }) {
                                return;
                            }
                            let window_closed = tracks_window && poll_checkout_child_exited(&child_slot);
                            if window_closed || step % 4 == 3 {
                                let updated = tokio::spawn(async { refresh_me().await })
                                    .await
                                    .ok()
                                    .and_then(|r| r.ok())
                                    .flatten();
                                if let Some(updated) = updated {
                                    let new_bal = updated.nexgems;
                                    if let Some(mut bal) = balance.try_write() {
                                        *bal = new_bal;
                                    }
                                    if new_bal > req.initial_balance {
                                        kill_checkout_child(&child_slot);
                                        if let Some(mut st) = checkout_state.try_write() {
                                            *st = CheckoutState::Completed {
                                                new_balance: new_bal,
                                            };
                                        }
                                        return;
                                    }
                                }
                                if window_closed {
                                    tracing::info!("PayNow checkout window closed without completed purchase; closing waiting overlay");
                                    *req_seq.write() += 1;
                                    pending_req.set(None);
                                    checkout_state.set(CheckoutState::Idle);
                                    dispatch_done.close_nexgems_modal();
                                    return;
                                }
                            }
                        }
                    }
                    Err(err) => {
                        tracing::error!(slug = %req.slug, error = %err, "PayNow checkout failed");
                        if let Some(mut st) = checkout_state.try_write() {
                            *st = CheckoutState::Error(err);
                        }
                    }
                }
            });
        });

        if !open {
            return rect().into_element();
        }

        let current_balance = *balance.read();
        let current_state = checkout_state.read().clone();
        let in_checkout_view = !matches!(
            current_state,
            CheckoutState::Idle | CheckoutState::Error(_)
        );

        let dispatch_close = dispatch.clone();
        let close_slot_scrim = webview_child.clone();
        let close_slot_x = webview_child.clone();
        let close_slot_page = webview_child.clone();
        let top_tiers = &NEXGEMS_TIERS[..NEXGEMS_TIERS.len().min(4)];
        let bottom_tiers = &NEXGEMS_TIERS[NEXGEMS_TIERS.len().min(4)..];

        OverlayPopup::new()
            .on_close(move |()| {
                kill_checkout_child(&close_slot_scrim);
                *req_seq.write() += 1;
                pending_req.set(None);
                checkout_state.set(CheckoutState::Idle);
                dispatch_close.close_nexgems_modal();
            })
            .child(
                rect()
                    .width(Size::window_percent(100.))
                    .height(Size::window_percent(100.))
                    .center()
                    .child(
                        popup_surface(intro)
                            .width(Size::px(740.))
                            .padding(Gaps::new_symmetric(22., 24.))
                            .spacing(16.)
                            .child(
                                rect()
                                    .horizontal()
                                    .width(Size::fill())
                                    .main_align(Alignment::SpaceBetween)
                                    .cross_align(Alignment::Center)
                                    .child(
                                        rect()
                                            .horizontal()
                                            .spacing(10.)
                                            .cross_align(Alignment::Center)
                                            .child(AssetImage::new("gala-logo.png", 24.))
                                            .child(
                                                label()
                                                    .text(if in_checkout_view {
                                                        "PayNow Checkout"
                                                    } else {
                                                        "Purchase NexGems"
                                                    })
                                                    .font_size(text_size(18.))
                                                    .font_weight(FontWeight::BOLD)
                                                    .color(colors::fg_primary()),
                                            ),
                                    )
                                    .child(
                                        rect()
                                            .horizontal()
                                            .spacing(8.)
                                            .cross_align(Alignment::Center)
                                            .child(
                                                Button::new()
                                                    .secondary()
                                                    .text("Open Website")
                                                    .on_press(move |_| {
                                                        let _ = open::that(STORE_WEBSITE_URL);
                                                    }),
                                            )
                                            .child(
                                                rect()
                                                    .horizontal()
                                                    .spacing(6.)
                                                    .padding(Gaps::new_symmetric(6., 12.))
                                                    .corner_radius(rounded(8.))
                                                    .background(colors::component_bg())
                                                    .border(border_all_color(
                                                        1.,
                                                        colors::component_border(),
                                                    ))
                                                    .cross_align(Alignment::Center)
                                                    .child(AssetImage::new("nexgems.png", 16.))
                                                    .child(
                                                        label()
                                                            .text(if is_signed_in {
                                                                format!("{current_balance}")
                                                            } else {
                                                                "Sign in".to_string()
                                                            })
                                                            .font_size(text_size(13.))
                                                            .font_weight(FontWeight::BOLD)
                                                            .max_lines(1)
                                                            .color(colors::fg_primary()),
                                                    ),
                                            )
                                            .child(
                                                Button::new()
                                                    .ghost()
                                                    .icon()
                                                    .child(Icon::new(IconType::X))
                                                    .on_press(move |_| {
                                                        kill_checkout_child(&close_slot_x);
                                                        *req_seq.write() += 1;
                                                        pending_req.set(None);
                                                        checkout_state.set(CheckoutState::Idle);
                                                        dispatch.close_nexgems_modal();
                                                    }),
                                            ),
                                    ),
                            )
                            .child(if in_checkout_view {
                                render_checkout_page(
                                    &current_state,
                                    &gala_username,
                                    checkout_state,
                                    pending_req,
                                    req_seq,
                                    close_slot_page,
                                )
                            } else {
                                rect()
                                    .vertical()
                                    .width(Size::fill())
                                    .spacing(12.)
                                    .cross_align(Alignment::Center)
                                    .maybe_child(match &current_state {
                                        CheckoutState::Error(err) => Some(
                                            rect()
                                                .width(Size::fill())
                                                .padding(Gaps::new_symmetric(10., 12.))
                                                .corner_radius(rounded(10.))
                                                .background(colors::component_bg())
                                                .border(border_all_color(1., colors::danger()))
                                                .child(
                                                    label()
                                                        .text(err.clone())
                                                        .font_size(text_size(12.5))
                                                        .color(colors::danger()),
                                                )
                                                .into_element(),
                                        ),
                                        _ => None,
                                    })
                                    .child(
                                        rect()
                                            .horizontal()
                                            .width(Size::fill())
                                            .main_align(Alignment::Center)
                                            .spacing(12.)
                                            .children(top_tiers.iter().map(|tier| {
                                                render_tier_card(
                                                    tier,
                                                    is_signed_in,
                                                    current_balance,
                                                    checkout_state,
                                                    pending_req,
                                                    req_seq,
                                                )
                                            })),
                                    )
                                    .maybe_child((!bottom_tiers.is_empty()).then(|| {
                                        rect()
                                            .horizontal()
                                            .width(Size::fill())
                                            .main_align(Alignment::Center)
                                            .spacing(12.)
                                            .children(bottom_tiers.iter().map(|tier| {
                                                render_tier_card(
                                                    tier,
                                                    is_signed_in,
                                                    current_balance,
                                                    checkout_state,
                                                    pending_req,
                                                    req_seq,
                                                )
                                            }))
                                    }))
                                    .into_element()
                            }),
                    ),
            )
            .into_element()
    }
}

fn render_checkout_page(
    state: &CheckoutState,
    gala_username: &str,
    mut checkout_state: State<CheckoutState>,
    mut pending_req: State<Option<PendingCheckoutRequest>>,
    mut req_seq: State<u64>,
    webview_child: std::sync::Arc<std::sync::Mutex<Option<std::process::Child>>>,
) -> Element {
    let body = match state {
        CheckoutState::Creating {
            tier_title,
            tier_amount,
            tier_price,
        } => rect()
            .vertical()
            .width(Size::fill())
            .padding(Gaps::new_all(18.))
            .corner_radius(rounded(12.))
            .background(colors::component_bg())
            .border(border_all_color(1., colors::component_border()))
            .spacing(12.)
            .cross_align(Alignment::Center)
            .child(
                rect()
                    .horizontal()
                    .spacing(8.)
                    .cross_align(Alignment::Center)
                    .child(AssetImage::new("nexgems.png", 28.))
                    .child(
                        label()
                            .text(format!("{tier_amount} • {tier_title} ({tier_price})"))
                            .font_size(text_size(15.))
                            .font_weight(FontWeight::BOLD)
                            .color(colors::fg_primary()),
                    ),
            )
            .child(
                rect()
                    .horizontal()
                    .spacing(10.)
                    .cross_align(Alignment::Center)
                    .child(Spinner::new(16.))
                    .child(
                        label()
                            .text(format!(
                                "Preparing PayNow checkout for {gala_username}..."
                            ))
                            .font_size(text_size(13.))
                            .color(colors::fg_secondary()),
                    ),
            )
            .into_element(),
        CheckoutState::WaitingPayment {
            tier_title,
            tier_amount,
            tier_price,
            checkout_url,
            ..
        } => {
            let url_inapp = checkout_url.clone();
            let url_web = checkout_url.clone();
            let slot_reopen = webview_child.clone();
            rect()
                .vertical()
                .width(Size::fill())
                .padding(Gaps::new_all(18.))
                .corner_radius(rounded(12.))
                .background(colors::component_bg())
                .border(border_all_color(1., colors::brand()))
                .spacing(14.)
                .cross_align(Alignment::Center)
                .child(
                    rect()
                        .horizontal()
                        .spacing(8.)
                        .cross_align(Alignment::Center)
                        .child(AssetImage::new("nexgems.png", 32.))
                        .child(
                            label()
                                .text(format!("{tier_amount} • {tier_title} ({tier_price})"))
                                .font_size(text_size(16.))
                                .font_weight(FontWeight::BOLD)
                                .color(colors::fg_primary()),
                        ),
                )
                .child(
                    label()
                        .text(format!("Account: {gala_username}"))
                        .font_size(text_size(12.5))
                        .color(colors::fg_secondary()),
                )
                .child(
                    rect()
                        .horizontal()
                        .spacing(10.)
                        .cross_align(Alignment::Center)
                        .child(Spinner::new(16.))
                        .child(
                            label()
                                .text("PayNow Checkout is open. Waiting for payment confirmation...")
                                .font_size(text_size(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .color(colors::fg_primary()),
                        ),
                )
                .child(
                    rect()
                        .horizontal()
                        .spacing(10.)
                        .child(
                            Button::new()
                                .primary()
                                .text("Open PayNow Checkout")
                                .on_press(move |_| {
                                    kill_checkout_child(&slot_reopen);
                                    if let Some(child) = spawn_in_app_checkout(&url_inapp)
                                        && let Ok(mut guard) = slot_reopen.lock()
                                    {
                                        *guard = Some(child);
                                    }
                                }),
                        )
                        .child(
                            Button::new()
                                .secondary()
                                .text("Open in Browser")
                                .on_press(move |_| {
                                    let _ = open::that(&url_web);
                                }),
                        ),
                )
                .into_element()
        }
        CheckoutState::Completed { new_balance } => rect()
            .vertical()
            .width(Size::fill())
            .padding(Gaps::new_all(18.))
            .corner_radius(rounded(12.))
            .background(colors::component_bg())
            .border(border_all_color(1., colors::success()))
            .spacing(10.)
            .cross_align(Alignment::Center)
            .child(AssetImage::new("nexgems.png", 36.))
            .child(
                label()
                    .text(format!("Payment confirmed! New balance: {new_balance}"))
                    .font_size(text_size(15.))
                    .font_weight(FontWeight::BOLD)
                    .color(colors::success()),
            )
            .into_element(),
        _ => rect().into_element(),
    };

    rect()
        .vertical()
        .width(Size::fill())
        .spacing(12.)
        .child(
            rect()
                .horizontal()
                .width(Size::fill())
                .main_align(Alignment::Start)
                .child(
                    Button::new()
                        .secondary()
                        .text("← Back to Offers")
                        .on_press(move |_| {
                            kill_checkout_child(&webview_child);
                            *req_seq.write() += 1;
                            pending_req.set(None);
                            checkout_state.set(CheckoutState::Idle);
                        }),
                ),
        )
        .child(body)
        .into_element()
}

fn render_tier_card(
    tier: &NexGemsTier,
    is_signed_in: bool,
    current_balance: i64,
    mut checkout_state: State<CheckoutState>,
    mut pending_req: State<Option<PendingCheckoutRequest>>,
    mut req_seq: State<u64>,
) -> Element {
    let slug = tier.slug.to_string();
    let title = tier.title.to_string();
    let amount = tier.amount;
    let price = tier.price.to_string();
    let is_busy = matches!(
        &*checkout_state.read(),
        CheckoutState::Creating { .. } | CheckoutState::WaitingPayment { .. }
    );

    rect()
        .vertical()
        .width(Size::px(164.))
        .padding(Gaps::new_symmetric(14., 10.))
        .corner_radius(rounded(12.))
        .background(colors::component_bg())
        .border(border_all_color(1., colors::component_border()))
        .cross_align(Alignment::Center)
        .spacing(8.)
        .child(
            rect()
                .horizontal()
                .width(Size::fill())
                .main_align(Alignment::End)
                .height(Size::px(20.))
                .maybe_child(tier.badge.map(|badge| {
                    rect()
                        .padding(Gaps::new_symmetric(2., 8.))
                        .corner_radius(rounded(6.))
                        .background(colors::success())
                        .child(
                            label()
                                .text(badge)
                                .font_size(text_size(10.))
                                .font_weight(FontWeight::BOLD)
                                .max_lines(1)
                                .color(colors::fg_primary()),
                        )
                })),
        )
        .child(AssetImage::new("nexgems.png", 40.))
        .child(
            rect()
                .vertical()
                .cross_align(Alignment::Center)
                .spacing(2.)
                .child(
                    label()
                        .text(format!("{}", tier.amount))
                        .font_size(text_size(16.))
                        .font_weight(FontWeight::BOLD)
                        .max_lines(1)
                        .color(colors::fg_primary()),
                )
                .child(
                    label()
                        .text(tier.title)
                        .font_size(text_size(11.5))
                        .max_lines(1)
                        .color(colors::fg_secondary()),
                ),
        )
        .child(
            Button::new()
                .primary()
                .width(Size::px(136.))
                .text(tier.price)
                .disabled(!is_signed_in || is_busy)
                .on_press(move |_| {
                    let next_nonce = *req_seq.peek() + 1;
                    req_seq.set(next_nonce);
                    checkout_state.set(CheckoutState::Creating {
                        tier_title: title.clone(),
                        tier_amount: amount,
                        tier_price: price.clone(),
                    });
                    pending_req.set(Some(PendingCheckoutRequest {
                        nonce: next_nonce,
                        slug: slug.clone(),
                        title: title.clone(),
                        amount,
                        price: price.clone(),
                        initial_balance: current_balance,
                    }));
                }),
        )
        .into_element()
}
