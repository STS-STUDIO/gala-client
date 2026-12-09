// Modified by STS Studio - 2026
use freya::prelude::*;
use oneclient_polyplus::gala_account::{
    self, DevAccessResult, check_dev_access, poll_browser_session, sign_in_password,
    start_browser_session,
};

use crate::components::{
    AssetImage, Button, Icon, IconType, Spinner, TextInput, UpdatePromptOverlay,
    window_controls,
};
use crate::hooks::use_provide_overlay_claims;
use crate::theme::{self, colors, rounded, text_size};
use crate::ui::border_all_color;

const OFFICIAL_DOWNLOAD_URL: &str = "https://galaclient.com/download";

#[derive(Clone, PartialEq)]
enum GatePhase {
    Checking,
    Unauthenticated,
    Forbidden {
        username: Option<String>,
        message: String,
    },
    NetworkError(String),
}

#[derive(PartialEq)]
pub struct DevAccessGate {
    authorized: State<bool>,
}

impl DevAccessGate {
    pub fn new(authorized: State<bool>) -> Self {
        Self { authorized }
    }
}

impl Component for DevAccessGate {
    fn render(&self) -> impl IntoElement {
        use_provide_overlay_claims();

        let phase = use_state(|| GatePhase::Checking);
        let mut check_seq = use_state(|| 0u64);
        let busy = use_state(|| false);
        let mut status_msg = use_state(|| None::<String>);
        let mut identifier = use_state(String::new);
        let password = use_state(String::new);
        let authorized = self.authorized;

        let seq_val = *check_seq.read();
        use_side_effect_with_deps(&seq_val, move |_| {
            let mut phase = phase;
            let mut authorized = authorized;
            let mut busy = busy;
            spawn(async move {
                phase.set(GatePhase::Checking);
                match check_dev_access().await {
                    DevAccessResult::Authorized(_) => {
                        authorized.set(true);
                    }
                    DevAccessResult::Unauthenticated => {
                        phase.set(GatePhase::Unauthenticated);
                    }
                    DevAccessResult::Forbidden { username, message } => {
                        phase.set(GatePhase::Forbidden { username, message });
                    }
                    DevAccessResult::NetworkError(err) => {
                        phase.set(GatePhase::NetworkError(err));
                    }
                }
                busy.set(false);
            });
        });

        let trigger_password_signin = {
            let mut check_seq = check_seq;
            let mut busy = busy;
            let mut status_msg = status_msg;
            let identifier = identifier;
            let password = password;
            move || {
                if *busy.peek() {
                    return;
                }
                let id_val = identifier.read().trim().to_string();
                let pw_val = password.read().clone();
                if id_val.is_empty() || pw_val.is_empty() {
                    status_msg.set(Some("Enter your developer email or username and password.".into()));
                    return;
                }
                busy.set(true);
                status_msg.set(Some("Signing in and verifying developer access...".into()));
                spawn(async move {
                    match sign_in_password(&id_val, &pw_val).await {
                        Ok(_) => {
                            status_msg.set(None);
                            *check_seq.write() += 1;
                        }
                        Err(err) => {
                            status_msg.set(Some(err));
                            busy.set(false);
                        }
                    }
                });
            }
        };

        let on_browser_signin = {
            let mut check_seq = check_seq;
            let mut busy = busy;
            let mut status_msg = status_msg;
            move |_| {
                if *busy.peek() {
                    return;
                }
                busy.set(true);
                status_msg.set(Some("Opening galaclient.com in your browser...".into()));
                spawn(async move {
                    match start_browser_session().await {
                        Ok(started) => {
                            let _ = open::that(&started.auth_url);
                            status_msg.set(Some(
                                "Complete sign-in in your browser to verify developer access..."
                                    .into(),
                            ));
                            for _ in 0..120 {
                                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                                match poll_browser_session(&started.session_id).await {
                                    Ok(Some(_)) => {
                                        status_msg.set(None);
                                        *check_seq.write() += 1;
                                        return;
                                    }
                                    Ok(None) => {}
                                    Err(err) => {
                                        status_msg.set(Some(err));
                                        busy.set(false);
                                        return;
                                    }
                                }
                            }
                            status_msg.set(Some("Sign-in timed out. Please try again.".into()));
                        }
                        Err(err) => status_msg.set(Some(err)),
                    }
                    busy.set(false);
                });
            }
        };

        let cur_phase = phase.read().clone();
        let is_busy = *busy.read();
        let is_checking = matches!(cur_phase, GatePhase::Checking);
        let cur_status = status_msg.read().clone();

        let (headline, description, forbidden_user) = match &cur_phase {
            GatePhase::Checking => (
                "Verifying Developer Access".to_string(),
                "Checking your Gala Account authorization for Gala Client (Dev)...".to_string(),
                None,
            ),
            GatePhase::Unauthenticated => (
                "Developer Access Only".to_string(),
                "Gala Client (Dev) is an internal testing build restricted to Gala Client developers. Public players should install the official Gala Client release.".to_string(),
                None,
            ),
            GatePhase::Forbidden { username, message } => (
                "Access Restricted".to_string(),
                message.clone(),
                username.clone(),
            ),
            GatePhase::NetworkError(err) => (
                "Verification Unavailable".to_string(),
                format!("Could not verify developer access ({err}). Connect to the internet and retry."),
                None,
            ),
        };

        let mut submit_id = trigger_password_signin.clone();
        let mut submit_pw = trigger_password_signin.clone();
        let mut submit_btn = trigger_password_signin;

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .background(colors::page())
            .color(colors::fg_primary())
            .vertical()
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::px(theme::NAVBAR_HEIGHT_PX))
                    .child(
                        rect()
                            .horizontal()
                            .width(Size::fill())
                            .height(Size::fill())
                            .content(Content::Flex)
                            .cross_align(Alignment::Center)
                            .padding(Gaps::new(
                                0.,
                                20.,
                                0.,
                                if cfg!(target_os = "macos") { 84. } else { 20. },
                            ))
                            .child(
                                rect()
                                    .horizontal()
                                    .cross_align(Alignment::Center)
                                    .spacing(10.)
                                    .child(AssetImage::new("gala-logo.png", 24.))
                                    .child(
                                        label()
                                            .text("GALA CLIENT (DEV)")
                                            .font_size(text_size(14.))
                                            .font_weight(FontWeight::BOLD)
                                            .color(colors::fg_primary()),
                                    ),
                            )
                            .child(rect().width(Size::flex(1.0)).height(Size::fill()))
                            .child(window_controls()),
                    )
                    .child(
                        rect()
                            .window_drag()
                            .width(Size::window_percent(100.))
                            .height(Size::px(theme::NAVBAR_HEIGHT_PX))
                            .position(Position::new_absolute().top(0.).left(0.).right(0.)),
                    ),
            )
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::flex(1.0))
                    .center()
                    .padding(Gaps::new_all(24.))
                    .child(
                        rect()
                            .width(Size::px(460.))
                            .padding(Gaps::new_all(28.))
                            .spacing(16.)
                            .corner_radius(rounded(16.))
                            .background(colors::component_bg())
                            .border(border_all_color(1., colors::component_border()))
                            .child(
                                rect()
                                    .horizontal()
                                    .cross_align(Alignment::Center)
                                    .spacing(12.)
                                    .child(AssetImage::new("gala-logo.png", 36.))
                                    .child(
                                        rect()
                                            .vertical()
                                            .spacing(3.)
                                            .child(
                                                label()
                                                    .text(headline)
                                                    .font_size(text_size(20.))
                                                    .font_weight(FontWeight::BOLD)
                                                    .color(colors::fg_primary()),
                                            )
                                            .child(
                                                label()
                                                    .text("Internal Build • YughX Developer Channel")
                                                    .font_size(text_size(12.))
                                                    .color(colors::brand()),
                                            ),
                                    ),
                            )
                            .child(
                                label()
                                    .text(description)
                                    .font_size(text_size(13.))
                                    .color(colors::fg_secondary()),
                            )
                            .maybe_child(forbidden_user.map(|uname| {
                                rect()
                                    .horizontal()
                                    .width(Size::fill())
                                    .main_align(Alignment::SpaceBetween)
                                    .cross_align(Alignment::Center)
                                    .padding(Gaps::new_symmetric(10., 12.))
                                    .corner_radius(rounded(10.))
                                    .background(colors::page())
                                    .border(border_all_color(1., colors::component_border()))
                                    .child(
                                        label()
                                            .text(format!("Signed in as @{uname} (not authorized)"))
                                            .font_size(text_size(12.5))
                                            .color(colors::fg_primary()),
                                    )
                                    .child(
                                        Button::new()
                                            .ghost()
                                            .small()
                                            .on_press(move |_| {
                                                let _ = gala_account::clear();
                                                identifier.set(String::new());
                                                status_msg.set(None);
                                                *check_seq.write() += 1;
                                            })
                                            .text("Sign out"),
                                    )
                                    .into_element()
                            }))
                            .child(if is_checking {
                                rect()
                                    .width(Size::fill())
                                    .padding(Gaps::new_symmetric(18., 0.))
                                    .center()
                                    .child(Spinner::new(28.))
                                    .into_element()
                            } else {
                                rect()
                                    .vertical()
                                    .width(Size::fill())
                                    .spacing(12.)
                                    .child(
                                        Button::new()
                                            .primary()
                                            .width(Size::fill())
                                            .on_press(move |_| {
                                                let _ = open::that(OFFICIAL_DOWNLOAD_URL);
                                            })
                                            .child(Icon::new(IconType::Download01).size(15.))
                                            .text("Download Official Gala Client"),
                                    )
                                    .child(
                                        rect()
                                            .width(Size::fill())
                                            .height(Size::px(1.))
                                            .background(colors::component_border()),
                                    )
                                    .child(
                                        label()
                                            .text("Developer Sign-In")
                                            .font_size(text_size(13.))
                                            .font_weight(FontWeight::SEMI_BOLD)
                                            .color(colors::fg_primary()),
                                    )
                                    .child(
                                        TextInput::new(identifier)
                                            .width(Size::fill())
                                            .placeholder("Developer email or Gala username")
                                            .on_submit(move |_| submit_id()),
                                    )
                                    .child(
                                        TextInput::new(password)
                                            .width(Size::fill())
                                            .mode(InputMode::Hidden('•'))
                                            .placeholder("Password")
                                            .on_submit(move |_| submit_pw()),
                                    )
                                    .child(
                                        rect()
                                            .horizontal()
                                            .width(Size::fill())
                                            .spacing(8.)
                                            .child(
                                                Button::new()
                                                    .secondary()
                                                    .width(Size::flex(1.0))
                                                    .enabled(!is_busy)
                                                    .on_press(move |_| submit_btn())
                                                    .text("Unlock with Password"),
                                            )
                                            .child(
                                                Button::new()
                                                    .secondary()
                                                    .width(Size::flex(1.0))
                                                    .enabled(!is_busy)
                                                    .on_press(on_browser_signin)
                                                    .text("Sign in in Browser"),
                                            ),
                                    )
                                    .child(
                                        Button::new()
                                            .ghost()
                                            .width(Size::fill())
                                            .enabled(!is_busy)
                                            .on_press(move |_| {
                                                *check_seq.write() += 1;
                                            })
                                            .text("Retry Verification"),
                                    )
                                    .maybe_child(cur_status.map(|msg| {
                                        label()
                                            .text(msg)
                                            .font_size(text_size(12.))
                                            .color(colors::fg_secondary())
                                            .into_element()
                                    }))
                                    .into_element()
                            }),
                    ),
            )
            .child(UpdatePromptOverlay)
    }
}
