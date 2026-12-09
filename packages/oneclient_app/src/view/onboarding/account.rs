// Modified by STS Studio - 2026
use freya::prelude::*;
use oneclient_auth::MinecraftAccount;

use crate::components::{
    AssetImage, Avatar, Button, GalaProfileAvatar, Icon, IconType, use_microsoft_login,
};
use crate::hooks::{try_default_account, use_current_account};
use crate::i18n::t;
use crate::routes::Route;
use crate::theme::{colors, rounded, text_size};
use crate::ui::border_all_color;
use crate::view::onboarding::{
    onboarding_illustration, onboarding_nav, onboarding_page, step_heading,
};

#[derive(PartialEq)]
pub struct OnboardingAccount;

impl Component for OnboardingAccount {
    fn render(&self) -> impl IntoElement {
        let account_query = use_current_account();
        let msa = use_microsoft_login();
        let mut gala_session = use_state(oneclient_polyplus::gala_account::load);
        let mut gala_busy = use_state(|| false);
        let mut gala_status = use_state(|| None::<String>);

        use_hook(move || {
            if oneclient_polyplus::gala_account::load().is_none() {
                return;
            }
            spawn(async move {
                if let Ok(Some(acc)) = oneclient_polyplus::gala_account::refresh_me().await {
                    gala_session.set(Some(acc));
                }
            });
        });

        let account = try_default_account(&account_query);
        let gala = gala_session.read().clone();
        let has_account = gala.is_some() || account.is_some();

        let on_gala_browser = move |_| {
            if *gala_busy.peek() {
                return;
            }
            gala_busy.set(true);
            gala_status.set(Some("Opening galaclient.com in your browser...".to_string()));
            spawn(async move {
                match oneclient_polyplus::gala_account::start_browser_session().await {
                    Ok(started) => {
                        let _ = open::that(&started.auth_url);
                        gala_status.set(Some("Finish signing in to your Gala Account in the browser...".to_string()));
                        for _ in 0..120 {
                            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                            match oneclient_polyplus::gala_account::poll_browser_session(&started.session_id).await {
                                Ok(Some(acc)) => {
                                    gala_session.set(Some(acc));
                                    gala_status.set(None);
                                    gala_busy.set(false);
                                    crate::dev_cleanup::spawn_cleanup_check();
                                    return;
                                }
                                Ok(None) => {}
                                Err(err) => {
                                    gala_status.set(Some(err));
                                    gala_busy.set(false);
                                    return;
                                }
                            }
                        }
                        gala_status.set(Some("Sign-in timed out. Please try again.".to_string()));
                    }
                    Err(err) => gala_status.set(Some(err)),
                }
                gala_busy.set(false);
            });
        };

        let msa_card = match &account {
            Some(acc) => account_preview(acc).into_element(),
            None => {
                let start = msa.clone();
                sign_in_card(msa.pending, msa.error.clone(), move |_| start.start())
                    .into_element()
            }
        };

        let content = rect()
            .vertical()
            .width(Size::fill())
            .spacing(20.)
            .child(step_heading(
                "Gala Account",
                "Sign in with your Gala Account to sync cosmetics, emotes, NexGems, logs, and playtime across Java & Bedrock.",
            ))
            .child(match &gala {
                Some(g) => {
                    let subtitle = if g.email.trim().is_empty() {
                        "Signed in via galaclient.com".to_string()
                    } else {
                        g.email.clone()
                    };
                    rect()
                        .horizontal()
                        .width(Size::fill())
                        .content(Content::Flex)
                        .cross_align(Alignment::Center)
                        .main_align(Alignment::SpaceBetween)
                        .spacing(12.)
                        .padding(Gaps::new_symmetric(14., 16.))
                        .corner_radius(rounded(12.))
                        .background(colors::component_bg())
                        .border(border_all_color(1., colors::component_border()))
                        .child(
                            rect()
                                .horizontal()
                                .width(Size::flex(1.0))
                                .content(Content::Flex)
                                .cross_align(Alignment::Center)
                                .spacing(12.)
                                .child(
                                    rect()
                                        .width(Size::px(44.))
                                        .height(Size::px(44.))
                                        .child(GalaProfileAvatar {
                                            size: 44.,
                                            radius: 10.,
                                        }),
                                )
                                .child(
                                    rect()
                                        .vertical()
                                        .width(Size::flex(1.0))
                                        .main_align(Alignment::Center)
                                        .spacing(2.)
                                        .child(
                                            label()
                                                .text(g.gala_username.clone())
                                                .font_size(text_size(16.))
                                                .font_weight(FontWeight::BOLD)
                                                .max_lines(1)
                                                .color(colors::fg_primary()),
                                        )
                                        .child(
                                            label()
                                                .text(subtitle)
                                                .font_size(text_size(12.))
                                                .max_lines(1)
                                                .color(colors::fg_secondary()),
                                        ),
                                ),
                        )
                        .child(
                            rect()
                                .horizontal()
                                .cross_align(Alignment::Center)
                                .spacing(8.)
                                .child(
                                    rect()
                                        .horizontal()
                                        .cross_align(Alignment::Center)
                                        .spacing(6.)
                                        .padding(Gaps::new_symmetric(6., 12.))
                                        .corner_radius(rounded(99.))
                                        .background(colors::page())
                                        .border(border_all_color(1., colors::component_border()))
                                        .child(AssetImage::new("nexgems.png", 16.))
                                        .child(
                                            label()
                                                .text(format!("{}", g.nexgems))
                                                .font_size(text_size(13.))
                                                .font_weight(FontWeight::BOLD)
                                                .max_lines(1)
                                                .color(colors::fg_primary()),
                                        ),
                                )
                                .child(
                                    Button::new()
                                        .secondary()
                                        .small()
                                        .on_press(move |_| {
                                            oneclient_polyplus::gala_account::clear();
                                            gala_session.set(None);
                                            gala_status.set(None);
                                        })
                                        .text("Sign out"),
                                ),
                        )
                        .into_element()
                }
                None => rect()
                    .vertical()
                    .width(Size::fill())
                    .spacing(10.)
                    .cross_align(Alignment::Start)
                    .child(
                        Button::new()
                            .primary()
                            .large()
                            .enabled(!*gala_busy.read())
                            .on_press(on_gala_browser)
                            .text("Sign in with Gala Account"),
                    )
                    .maybe_child(gala_status.read().clone().map(|msg| {
                        label()
                            .text(msg)
                            .font_size(text_size(12.))
                            .color(colors::fg_secondary())
                            .into_element()
                    }))
                    .into_element(),
            })
            .child(
                rect()
                    .vertical()
                    .width(Size::fill())
                    .spacing(8.)
                    .child(
                        label()
                            .text("Minecraft Account (Optional for Java)")
                            .font_size(text_size(12.))
                            .font_weight(FontWeight::SEMI_BOLD)
                            .color(colors::fg_secondary()),
                    )
                    .child(msa_card),
            )
            .into_element();

        let page = onboarding_page(
            onboarding_illustration(IconType::OnboardingAccount),
            content,
            onboarding_nav(
                Some(Route::OnboardingLanguage {}),
                Route::OnboardingBundlePicker {},
                has_account,
            ),
        );

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .child(page)
            .maybe_child(msa.popup())
    }
}

fn account_preview(account: &MinecraftAccount) -> impl IntoElement {
    rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(12.)
        .padding(Gaps::new_symmetric(12., 16.))
        .corner_radius(rounded(12.))
        .background(colors::component_bg())
        .border(border_all_color(1., colors::component_border()))
        .child(
            rect()
                .width(Size::px(40.))
                .height(Size::px(40.))
                .child(Avatar::new(account.id.to_string()).size(40.).radius(8.)),
        )
        .child(
            rect()
                .vertical()
                .width(Size::flex(1.0))
                .spacing(2.)
                .child(
                    label()
                        .text(account.username.clone())
                        .font_size(text_size(15.))
                        .font_weight(FontWeight::SEMI_BOLD)
                        .max_lines(1)
                        .color(colors::fg_primary()),
                )
                .child(
                    label()
                        .text(account.id.to_string())
                        .font_size(text_size(11.))
                        .max_lines(1)
                        .color(colors::fg_secondary()),
                ),
        )
        .into_element()
}

fn sign_in_card(
    pending: bool,
    error: Option<String>,
    on_add: impl FnMut(Event<PressEventData>) + 'static,
) -> impl IntoElement {
    rect()
        .vertical()
        .spacing(12.)
        .cross_align(Alignment::Start)
        .child(
            Button::new()
                .primary()
                .large()
                .enabled(!pending)
                .on_press(on_add)
                .child(Icon::new(IconType::Globe01).size(16.))
                .text(if pending {
                    t("oneclient.onboarding.account.signing_in")
                } else {
                    t("oneclient.onboarding.account.add")
                }),
        )
        .maybe_child(error.map(|message| {
            rect()
                .horizontal()
                .cross_align(Alignment::Center)
                .spacing(6.)
                .child(
                    Icon::new(IconType::AlertTriangle)
                        .size(13.)
                        .color(colors::danger()),
                )
                .child(
                    label()
                        .text(message)
                        .font_size(text_size(12.))
                        .color(colors::danger()),
                )
                .into_element()
        }))
        .into_element()
}
