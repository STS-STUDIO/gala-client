// Added by STS Studio - 2026
use freya::elements::image::{AspectRatio, ImageCover};
use freya::prelude::*;
use freya::text_edit::Clipboard;
use oneclient_polyplus::beacon::{
    BEACON_PORTAL_URL, BEACON_PROMO_CODE, BEACON_QUEUE_URL, BeaconRewardClaimResponse,
    BeaconStatus, BeaconVerifyRequest, BeaconVerifyResponse, beacon_go_url, claim_beacon_reward,
    fetch_beacon_status, normalize_subdomain, verify_queue_launch,
};
use oneclient_polyplus::gala_account;

use crate::AppAssets;
use crate::components::{
    Button, Dropdown, Icon, IconType, OverlayPopup, ScrollArea, Spinner, TextInput,
    checkbox_labeled, popup_surface, use_popup_intro,
};
use crate::hooks::use_dispatch;
use crate::theme::{colors, rounded, text_size};
use crate::ui::border_all_color;

const BEACON_HERO_ASSET: &str = "backgrounds/beacon_hero.png";
const NEXGEMS_ASSET: &str = "nexgems.png";
const BEACON_PURPLE: Color = Color::from_rgb(0x21, 0x10, 0x54);
const BEACON_PURPLE_BORDER: Color = Color::from_argb(200, 0x8A, 0x63, 0xFF);
const BEACON_PURPLE_TINT: Color = Color::from_argb(130, 0x21, 0x10, 0x54);
const GOLD_ACCENT: Color = Color::from_rgb(0xF5, 0xB8, 0x41);

const SOFTWARE_OPTIONS: &[&str] = &["Paper", "Purpur", "Fabric", "Velocity", "Vanilla"];
const MC_VERSIONS: &[&str] = &[
    "1.21.5", "1.21.4", "1.21.1", "1.20.4", "1.19.4", "1.18.2", "1.16.5", "1.12.2", "1.8.9",
    "26.3", "26.2", "26.1",
];

#[derive(PartialEq)]
pub struct Servers;

impl Component for Servers {
    fn render(&self) -> impl IntoElement {
        let dispatch = use_dispatch();
        let mut status = use_state(|| None::<BeaconStatus>);
        let mut loading_status = use_state(|| true);
        let mut status_err = use_state(|| None::<String>);
        let mut refresh_seq = use_state(|| 0u64);

        // Setup Free Server Overlay state
        let mut show_setup_modal = use_state(|| false);
        let server_name = use_state(|| "Gala Survival".to_string());
        let subdomain = use_state(|| "my-gala-smp".to_string());
        let software_idx = use_state(|| 0usize);
        let version_idx = use_state(|| 1usize); // 1.21.4
        let crossplay = use_state(|| true);

        let otp_code = use_state(String::new);
        let verifying = use_state(|| false);
        let verify_result = use_state(|| None::<BeaconVerifyResponse>);
        let verify_err = use_state(|| None::<String>);

        // 1,000 FREE NexGems Partner Claim state
        let claim_order_input = use_state(String::new);
        let mut claiming = use_state(|| false);
        let mut claim_msg = use_state(|| None::<(bool, String)>);

        let gala_sess = gala_account::load();
        let gala_username_opt = gala_sess.as_ref().map(|s| s.gala_username.clone());

        let seq = *refresh_seq.read();
        use_side_effect_with_deps(&seq, move |_| {
            loading_status.set(true);
            status_err.set(None);
            spawn(async move {
                match fetch_beacon_status().await {
                    Ok(data) => {
                        status.set(Some(data));
                        status_err.set(None);
                    }
                    Err(err) => {
                        status_err.set(Some(err.to_string()));
                    }
                }
                loading_status.set(false);
            });
        });

        let mut trigger_claim_reward = {
            let claim_order_input = claim_order_input;
            let dispatch = dispatch.clone();
            move || {
                if *claiming.peek() {
                    return;
                }
                let Some(sess) = gala_account::load() else {
                    claim_msg.set(Some((
                        false,
                        "Sign in with your Gala Account first so we know where to credit your 1,000 NexGems."
                            .to_string(),
                    )));
                    return;
                };
                let order_val = claim_order_input.read().trim().to_string();
                let gala_name = sess.gala_username.clone();
                let token = sess.token.clone();
                claiming.set(true);
                claim_msg.set(None);
                let dispatch = dispatch.clone();
                spawn(async move {
                    match claim_beacon_reward(
                        &token,
                        (!order_val.is_empty()).then_some(order_val.as_str()),
                        Some(gala_name.as_str()),
                    )
                    .await
                    {
                        Ok(BeaconRewardClaimResponse {
                            ok: true,
                            new_balance,
                            message,
                            ..
                        }) => {
                            if let Some(bal) = new_balance
                                && let Some(mut cur) = gala_account::load()
                            {
                                cur.nexgems = bal;
                                let _ = gala_account::save(&cur);
                            }
                            let m = message.unwrap_or_else(|| {
                                "Credited 1,000 FREE NexGems to your Gala Account!".to_string()
                            });
                            claim_msg.set(Some((true, m.clone())));
                            dispatch.notify("1,000 NexGems Claimed").body(m).info().send();
                        }
                        Ok(resp) => {
                            let m = resp.error.or(resp.message).unwrap_or_else(|| {
                                "No unclaimed Beacon Hosting order matched your Gala Account yet."
                                    .to_string()
                            });
                            claim_msg.set(Some((false, m)));
                        }
                        Err(err) => {
                            claim_msg.set(Some((false, format!("Claim failed: {err}"))));
                        }
                    }
                    claiming.set(false);
                });
            }
        };

        let status_snapshot = status.read().clone();
        let is_loading = *loading_status.read();
        let is_claiming = *claiming.read();
        let hero_bytes = AppAssets::get_bytes(BEACON_HERO_ASSET).unwrap_or_default();
        let nexgems_bytes = AppAssets::get_bytes(NEXGEMS_ASSET).unwrap_or_default();

        let title = status_snapshot
            .as_ref()
            .map(|s| s.title.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("Beacon Cloud Servers")
            .to_string();
        let message = status_snapshot
            .as_ref()
            .map(|s| s.message.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(
                "Free 24/7 Cloud Servers powered by Beacon Hosting. Launch on-demand with custom domains & Java + Bedrock crossplay.",
            )
            .to_string();
        let node = status_snapshot
            .as_ref()
            .map(|s| s.node.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("EU London (Gala Dedicated Pool)")
            .to_string();
        let promo = status_snapshot
            .as_ref()
            .map(|s| s.promo.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(BEACON_PROMO_CODE)
            .to_string();
        let server_status = status_snapshot
            .as_ref()
            .map(|s| s.server_status.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("ready")
            .to_ascii_uppercase();
        let ram = status_snapshot
            .as_ref()
            .map(|s| s.specs.ram.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("4 GB DDR5")
            .to_string();
        let cpu = status_snapshot
            .as_ref()
            .map(|s| s.specs.cpu.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("2 AMD EPYC vCPUs")
            .to_string();
        let disk = status_snapshot
            .as_ref()
            .map(|s| s.specs.disk.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("25 GB NVMe SSD")
            .to_string();
        let network = status_snapshot
            .as_ref()
            .map(|s| s.specs.network.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("1 Gbps Anti-DDoS")
            .to_string();
        let store_link_default = beacon_go_url(None, gala_username_opt.as_deref());
        let starter_link = beacon_go_url(Some("starter"), gala_username_opt.as_deref());
        let plus_link = beacon_go_url(Some("plus"), gala_username_opt.as_deref());
        let pro_link = beacon_go_url(Some("pro"), gala_username_opt.as_deref());

        let promo_copy = promo.clone();
        let dispatch_promo = dispatch.clone();
        let status_err_val = status_err.read().clone();
        let claim_feedback = claim_msg.read().clone();

        let is_modal_open = *show_setup_modal.read();

        let store_btn_hero = store_link_default.clone();
        let store_btn_offer = store_link_default.clone();
        let store_btn_ad = pro_link.clone();
        let store_btn_modal = plus_link.clone();

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .child(
                ScrollArea::new()
                    .width(Size::fill())
                    .height(Size::fill())
                    .child(
                        rect()
                            .vertical()
                            .width(Size::fill())
                            .padding(Gaps::new(4., 40., 40., 40.))
                            .spacing(16.)
                            // Top page header
                            .child(
                                rect()
                                    .horizontal()
                                    .content(Content::Flex)
                                    .width(Size::fill())
                                    .main_align(Alignment::SpaceBetween)
                                    .cross_align(Alignment::Center)
                                    .spacing(16.)
                                    .child(
                                        rect()
                                            .vertical()
                                            .width(Size::flex(1.0))
                                            .spacing(4.)
                                            .child(
                                                label()
                                                    .text("Free Server · Beacon Hosting")
                                                    .font_size(text_size(28.))
                                                    .font_weight(FontWeight::SEMI_BOLD)
                                                    .color(colors::fg_strong()),
                                            )
                                            .child(
                                                label()
                                                    .text(
                                                        "Launch a free 24/7 cloud server on galaclient.com, or buy any paid plan with code NEXUS20 for 20% Off + 1,000 FREE NexGems.",
                                                    )
                                                    .font_size(text_size(12.5))
                                                    .color(colors::fg_secondary()),
                                            ),
                                    )
                                    .child(
                                        rect()
                                            .horizontal()
                                            .spacing(8.)
                                            .cross_align(Alignment::Center)
                                            .child(
                                                Button::new()
                                                    .primary()
                                                    .on_press(move |_| {
                                                        show_setup_modal.set(true);
                                                    })
                                                    .child(Icon::new(IconType::Play).size(14.))
                                                    .text("Start Free Server"),
                                            )
                                            .child(
                                                Button::new()
                                                    .secondary()
                                                    .on_press(move |_| {
                                                        let _ = Clipboard::set(promo_copy.clone());
                                                        dispatch_promo
                                                            .notify("Promo Code Copied")
                                                            .body(format!(
                                                                "Use {promo_copy} at checkout for 20% off + 1,000 FREE NexGems!"
                                                            ))
                                                            .info()
                                                            .send();
                                                    })
                                                    .child(Icon::new(IconType::Copy01).size(14.))
                                                    .text(format!("Code: {promo}")),
                                            )
                                            .child(
                                                Button::new()
                                                    .secondary()
                                                    .enabled(!is_loading)
                                                    .on_press(move |_| {
                                                        let next_seq = refresh_seq.peek().wrapping_add(1);
                                                        refresh_seq.set(next_seq);
                                                    })
                                                    .child(if is_loading {
                                                        Spinner::new(14.).into_element()
                                                    } else {
                                                        Icon::new(IconType::RefreshCw01).size(14.).into_element()
                                                    })
                                                    .text("Refresh"),
                                            ),
                                    ),
                            )
                            // Connection / pilot error banner (crisp alert + retry CTA)
                            .maybe_child(status_err_val.map(|err| {
                                rect()
                                    .horizontal()
                                    .content(Content::Flex)
                                    .width(Size::fill())
                                    .main_align(Alignment::SpaceBetween)
                                    .cross_align(Alignment::Center)
                                    .spacing(12.)
                                    .padding(Gaps::new_symmetric(12., 16.))
                                    .corner_radius(rounded(12.))
                                    .background(Color::from_argb(40, 239, 68, 68))
                                    .border(border_all_color(1., Color::from_argb(140, 239, 68, 68)))
                                    .child(
                                        rect()
                                            .horizontal()
                                            .content(Content::Flex)
                                            .width(Size::flex(1.0))
                                            .spacing(10.)
                                            .cross_align(Alignment::Center)
                                            .child(
                                                Icon::new(IconType::AlertTriangle)
                                                    .size(18.)
                                                    .color(colors::danger()),
                                            )
                                            .child(
                                                rect()
                                                    .vertical()
                                                    .width(Size::flex(1.0))
                                                    .spacing(2.)
                                                    .child(
                                                        label()
                                                            .text("Could not reach live galaclient.com Beacon pool status")
                                                            .font_size(text_size(13.))
                                                            .font_weight(FontWeight::SEMI_BOLD)
                                                            .color(colors::fg_strong()),
                                                    )
                                                    .child(
                                                        label()
                                                            .text(format!(
                                                                "{err} — You can still open the queue page or retry."
                                                            ))
                                                            .font_size(text_size(12.))
                                                            .color(colors::fg_secondary()),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        rect()
                                            .horizontal()
                                            .spacing(8.)
                                            .child(
                                                Button::new()
                                                    .secondary()
                                                    .small()
                                                    .on_press(move |_| {
                                                        let next_seq = refresh_seq.peek().wrapping_add(1);
                                                        refresh_seq.set(next_seq);
                                                    })
                                                    .child(Icon::new(IconType::RefreshCw01).size(13.))
                                                    .text("Retry"),
                                            )
                                            .child(
                                                Button::new()
                                                    .ghost()
                                                    .small()
                                                    .on_press(move |_| {
                                                        let _ = open::that(BEACON_QUEUE_URL);
                                                    })
                                                    .text("Open Queue"),
                                            ),
                                    )
                                    .into_element()
                            }))
                            // Hero banner with Beacon Hosting mainpage artwork
                            .child(
                                rect()
                                    .width(Size::fill())
                                    .height(Size::px(220.))
                                    .corner_radius(rounded(16.))
                                    .overflow(Overflow::Clip)
                                    .background(BEACON_PURPLE)
                                    .border(border_all_color(1.5, BEACON_PURPLE_BORDER))
                                    .child(
                                        ImageViewer::new(("beacon-hero-bg", hero_bytes))
                                            .width(Size::fill())
                                            .height(Size::fill())
                                            .aspect_ratio(AspectRatio::Max)
                                            .image_cover(ImageCover::Center)
                                            .position(Position::new_absolute().top(0.).left(0.)),
                                    )
                                    .child(
                                        rect()
                                            .width(Size::fill())
                                            .height(Size::fill())
                                            .position(Position::new_absolute().top(0.).left(0.))
                                            .background(
                                                LinearGradient::new()
                                                    .angle(-90.)
                                                    .stop((Color::from_argb(245, 0x21, 0x10, 0x54), 0.0))
                                                    .stop((Color::from_argb(215, 0x21, 0x10, 0x54), 56.0))
                                                    .stop((Color::from_argb(80, 0x14, 0x09, 0x34), 100.0)),
                                            ),
                                    )
                                    .child(
                                        rect()
                                            .vertical()
                                            .width(Size::fill())
                                            .height(Size::fill())
                                            .padding(Gaps::new_symmetric(22., 26.))
                                            .main_align(Alignment::SpaceBetween)
                                            .child(
                                                rect()
                                                    .horizontal()
                                                    .spacing(8.)
                                                    .cross_align(Alignment::Center)
                                                    .child(hero_badge("OFFICIAL PARTNER · BEACON HOSTING", BEACON_PURPLE))
                                                    .child(hero_badge(&format!("20% OFF · {promo}"), Color::from_rgb(0x4C, 0x2A, 0x9F)))
                                                    .child(hero_badge(&format!("POOL: {server_status}"), Color::from_rgb(0x16, 0x65, 0x34))),
                                            )
                                            .child(
                                                rect()
                                                    .vertical()
                                                    .width(Size::percent(64.))
                                                    .spacing(6.)
                                                    .child(
                                                        label()
                                                            .text(title)
                                                            .font_size(text_size(22.))
                                                            .font_weight(FontWeight::BOLD)
                                                            .color(Color::WHITE),
                                                    )
                                                    .child(
                                                        label()
                                                            .text(message)
                                                            .font_size(text_size(12.5))
                                                            .color(Color::from_argb(235, 224, 218, 255)),
                                                    ),
                                            )
                                            .child(
                                                rect()
                                                    .horizontal()
                                                    .spacing(10.)
                                                    .cross_align(Alignment::Center)
                                                    .child(
                                                        Button::new()
                                                            .primary()
                                                            .on_press(move |_| {
                                                                show_setup_modal.set(true);
                                                            })
                                                            .child(Icon::new(IconType::Play).size(14.))
                                                            .text("Configure & Start Free Server"),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .secondary()
                                                            .on_press(move |_| {
                                                                let _ = open::that(&store_btn_hero);
                                                            })
                                                            .child(Icon::new(IconType::Rocket02).size(14.))
                                                            .text("Buy Server -> Get 1,000 FREE NexGems"),
                                                    ),
                                            ),
                                    ),
                            )
                            // Sales-Boost Partner Offer Card: Buy Any Plan -> 1,000 FREE NexGems
                            .child(
                                rect()
                                    .vertical()
                                    .width(Size::fill())
                                    .padding(Gaps::new_all(18.))
                                    .spacing(12.)
                                    .corner_radius(rounded(14.))
                                    .background(Color::from_argb(140, 0x21, 0x10, 0x54))
                                    .border(border_all_color(1.5, Color::from_argb(175, 0xF5, 0xB8, 0x41)))
                                    .child(
                                        rect()
                                            .horizontal()
                                            .content(Content::Flex)
                                            .width(Size::fill())
                                            .main_align(Alignment::SpaceBetween)
                                            .cross_align(Alignment::Center)
                                            .spacing(14.)
                                            .child(
                                                rect()
                                                    .horizontal()
                                                    .content(Content::Flex)
                                                    .width(Size::flex(1.0))
                                                    .spacing(12.)
                                                    .cross_align(Alignment::Center)
                                                    .child(
                                                        ImageViewer::new(("nexgems-offer-icon", nexgems_bytes.clone()))
                                                            .width(Size::px(42.))
                                                            .height(Size::px(42.)),
                                                    )
                                                    .child(
                                                        rect()
                                                            .vertical()
                                                            .width(Size::flex(1.0))
                                                            .spacing(3.)
                                                            .child(
                                                                rect()
                                                                    .horizontal()
                                                                    .spacing(8.)
                                                                    .cross_align(Alignment::Center)
                                                                    .child(hero_badge("PARTNER BONUS OFFER", Color::from_rgb(0x92, 0x40, 0x0E)))
                                                                    .child(
                                                                        label()
                                                                            .text("Buy Any Server -> Get 1,000 FREE NexGems + 20% Off")
                                                                            .font_size(text_size(15.5))
                                                                            .font_weight(FontWeight::BOLD)
                                                                            .color(GOLD_ACCENT),
                                                                    ),
                                                            )
                                                            .child(
                                                                label()
                                                                    .text("Order via galaclient.com with promo code NEXUS20 and enter your Gala username at checkout, then click Claim 1,000 NexGems below.")
                                                                    .font_size(text_size(12.))
                                                                    .color(Color::from_argb(230, 234, 228, 255)),
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                rect()
                                                    .horizontal()
                                                    .spacing(8.)
                                                    .cross_align(Alignment::Center)
                                                    .child(
                                                        TextInput::new(claim_order_input)
                                                            .width(Size::px(185.))
                                                            .placeholder("Order ID (optional)"),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .secondary()
                                                            .on_press(move |_| {
                                                                let _ = open::that(&store_btn_offer);
                                                            })
                                                            .child(Icon::new(IconType::LinkExternal01).size(13.))
                                                            .text("Buy (20% Off)"),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .primary()
                                                            .enabled(!is_claiming)
                                                            .on_press(move |_| trigger_claim_reward())
                                                            .child(if is_claiming {
                                                                Spinner::new(13.).into_element()
                                                            } else {
                                                                Icon::new(IconType::CheckCircle).size(13.).into_element()
                                                            })
                                                            .text(if is_claiming {
                                                                "Checking..."
                                                            } else {
                                                                "Claim 1,000 NexGems"
                                                            }),
                                                    ),
                                            ),
                                    )
                                    .maybe_child(claim_feedback.map(|(ok, msg)| {
                                        let bg = if ok {
                                            Color::from_argb(40, 34, 197, 94)
                                        } else {
                                            Color::from_argb(40, 245, 158, 11)
                                        };
                                        let br = if ok {
                                            Color::from_argb(140, 34, 197, 94)
                                        } else {
                                            Color::from_argb(150, 245, 158, 11)
                                        };
                                        let fg = if ok {
                                            Color::from_rgb(134, 239, 172)
                                        } else {
                                            Color::from_rgb(253, 224, 71)
                                        };
                                        rect()
                                            .width(Size::fill())
                                            .padding(Gaps::new_symmetric(9., 12.))
                                            .corner_radius(rounded(8.))
                                            .background(bg)
                                            .border(border_all_color(1., br))
                                            .child(label().text(msg).font_size(text_size(12.)).color(fg))
                                            .into_element()
                                    })),
                            )
                            // Hardware spec tiles (4 columns cleanly flexed)
                            .child(
                                rect()
                                    .vertical()
                                    .width(Size::fill())
                                    .spacing(10.)
                                    .child(
                                        rect()
                                            .horizontal()
                                            .content(Content::Flex)
                                            .width(Size::fill())
                                            .main_align(Alignment::SpaceBetween)
                                            .cross_align(Alignment::Center)
                                            .child(
                                                label()
                                                    .text("Free Cloud Node Specifications")
                                                    .font_size(text_size(16.))
                                                    .font_weight(FontWeight::SEMI_BOLD)
                                                    .color(colors::fg_strong()),
                                            )
                                            .child(
                                                label()
                                                    .text(format!("Node: {node} · Java 25565 + Bedrock 19132"))
                                                    .font_size(text_size(12.))
                                                    .color(colors::fg_secondary()),
                                            ),
                                    )
                                    .child(
                                        rect()
                                            .horizontal()
                                            .content(Content::Flex)
                                            .width(Size::fill())
                                            .spacing(12.)
                                            .child(spec_tile("Memory", &ram))
                                            .child(spec_tile("Processor", &cpu))
                                            .child(spec_tile("Storage", &disk))
                                            .child(spec_tile("Protection", &network)),
                                    ),
                            )
                            // Dedicated Hosting Plans (3 balanced columns cleanly flexed)
                            .child(
                                rect()
                                    .vertical()
                                    .width(Size::fill())
                                    .spacing(10.)
                                    .child(
                                        rect()
                                            .horizontal()
                                            .content(Content::Flex)
                                            .width(Size::fill())
                                            .main_align(Alignment::SpaceBetween)
                                            .cross_align(Alignment::Center)
                                            .child(
                                                label()
                                                    .text("Dedicated Beacon Hosting Plans")
                                                    .font_size(text_size(16.5))
                                                    .font_weight(FontWeight::SEMI_BOLD)
                                                    .color(colors::fg_strong()),
                                            )
                                            .child(
                                                label()
                                                    .text("All paid upgrades include 20% Off (NEXUS20) + 1,000 FREE NexGems")
                                                    .font_size(text_size(12.))
                                                    .color(GOLD_ACCENT),
                                            ),
                                    )
                                    .child(
                                        rect()
                                            .horizontal()
                                            .content(Content::Flex)
                                            .width(Size::fill())
                                            .spacing(14.)
                                            .child(plan_card(
                                                "Starter SMP",
                                                "Best for friends & vanilla survival",
                                                "4 GB DDR5",
                                                "Queue Free or Upgrade",
                                                &[
                                                    "2 AMD EPYC vCPUs",
                                                    "25 GB NVMe SSD",
                                                    "Java + Bedrock Crossplay",
                                                    "1,000 NexGems on purchase",
                                                ],
                                                false,
                                                "Buy Starter (20% Off)",
                                                starter_link,
                                                Some(EventHandler::new(move |_| {
                                                    show_setup_modal.set(true);
                                                })),
                                            ))
                                            .child(plan_card(
                                                "Community Plus",
                                                "Recommended for plugins, SMPs & friends",
                                                "8 GB DDR5",
                                                "Includes +1,000 FREE NexGems",
                                                &[
                                                    "4 AMD EPYC vCPUs",
                                                    "60 GB NVMe SSD",
                                                    "Instant Zero-Queue Boot",
                                                    "Full SFTP + Scheduled Backups",
                                                ],
                                                true,
                                                "Deploy Plus + 1,000 NexGems",
                                                plus_link,
                                                None,
                                            ))
                                            .child(plan_card(
                                                "Pro Network",
                                                "High TPS for heavy modpacks & networks",
                                                "16 GB DDR5",
                                                "Includes +1,000 FREE NexGems",
                                                &[
                                                    "6 Dedicated vCPUs",
                                                    "120 GB NVMe SSD",
                                                    "Priority Support & Modpacks",
                                                    "Dual Proxy + L7 Anti-DDoS",
                                                ],
                                                false,
                                                "Deploy Pro + 1,000 NexGems",
                                                pro_link,
                                                None,
                                            )),
                                    ),
                            )
                            // Sponsored Ads Section (powers free queue servers)
                            .child(
                                rect()
                                    .vertical()
                                    .width(Size::fill())
                                    .spacing(10.)
                                    .child(
                                        rect()
                                            .horizontal()
                                            .content(Content::Flex)
                                            .width(Size::fill())
                                            .main_align(Alignment::SpaceBetween)
                                            .cross_align(Alignment::Center)
                                            .child(
                                                label()
                                                    .text("Sponsored Offers · Supporting Free Servers")
                                                    .font_size(text_size(14.5))
                                                    .font_weight(FontWeight::SEMI_BOLD)
                                                    .color(colors::fg_strong()),
                                            )
                                            .child(
                                                label()
                                                    .text("Revenue from partner offers keeps Free Servers 100% free")
                                                    .font_size(text_size(11.5))
                                                    .color(colors::fg_secondary()),
                                            ),
                                    )
                                    .child(
                                        rect()
                                            .horizontal()
                                            .content(Content::Flex)
                                            .width(Size::fill())
                                            .spacing(14.)
                                            .child(sponsor_ad_card(
                                                "SPONSORED PARTNER",
                                                "Beacon Hosting · Instant Always-On Upgrade",
                                                "Skip the ad queue forever, unlock Paper/Fabric 1-click modpack hosting, and claim 1,000 FREE NexGems with promo code NEXUS20.",
                                                "Claim 20% Off + 1,000 Gems",
                                                store_btn_ad,
                                                true,
                                            ))
                                            .child(sponsor_ad_card(
                                                "GALA STORE",
                                                "Exclusive Original Wings, Emotes & Capes",
                                                "Explore live-animated Java & Bedrock cosmetics built in-house for Gala Client at galaclient.com/store.",
                                                "Open galaclient.com/store",
                                                "https://galaclient.com/store".to_string(),
                                                false,
                                            )),
                                    ),
                            ),
                    ),
            )
            // Start Free Server Overlay Modal (mounted as dedicated Component so hooks stay unconditional)
            .maybe_child(is_modal_open.then(|| {
                SetupServerModal {
                    show_setup_modal,
                    server_name,
                    subdomain,
                    software_idx,
                    version_idx,
                    crossplay,
                    otp_code,
                    verifying,
                    verify_result,
                    verify_err,
                    refresh_seq,
                    gala_username_opt: gala_username_opt.clone(),
                    store_url_in_modal: store_btn_modal.clone(),
                }
            }))
            .into_element()
    }
}

#[derive(PartialEq)]
struct SetupServerModal {
    show_setup_modal: State<bool>,
    server_name: State<String>,
    subdomain: State<String>,
    software_idx: State<usize>,
    version_idx: State<usize>,
    crossplay: State<bool>,
    otp_code: State<String>,
    verifying: State<bool>,
    verify_result: State<Option<BeaconVerifyResponse>>,
    verify_err: State<Option<String>>,
    refresh_seq: State<u64>,
    gala_username_opt: Option<String>,
    store_url_in_modal: String,
}

impl Component for SetupServerModal {
    fn render(&self) -> impl IntoElement {
        let dispatch = use_dispatch();
        let progress = use_popup_intro();

        let mut show_setup_modal = self.show_setup_modal;
        let server_name = self.server_name;
        let subdomain = self.subdomain;
        let mut software_idx = self.software_idx;
        let mut version_idx = self.version_idx;
        let crossplay = self.crossplay;
        let otp_code = self.otp_code;
        let mut verifying = self.verifying;
        let mut verify_result = self.verify_result;
        let mut verify_err = self.verify_err;
        let mut refresh_seq = self.refresh_seq;
        let gala_username_opt = self.gala_username_opt.clone();
        let store_url_in_modal = self.store_url_in_modal.clone();

        let submit_otp = {
            let dispatch = dispatch.clone();
            move || {
                if *verifying.peek() {
                    return;
                }
                let raw_otp = otp_code.read().trim().to_string();
                let req = BeaconVerifyRequest {
                    code: raw_otp,
                    server_name: Some(server_name.read().trim().to_string())
                        .filter(|s| !s.is_empty()),
                    subdomain: Some(subdomain.read().clone()),
                    software: Some(
                        SOFTWARE_OPTIONS
                            .get(*software_idx.peek())
                            .copied()
                            .unwrap_or("Paper")
                            .to_string(),
                    ),
                    version: Some(
                        MC_VERSIONS
                            .get(*version_idx.peek())
                            .copied()
                            .unwrap_or("1.21.4")
                            .to_string(),
                    ),
                    crossplay: *crossplay.peek(),
                    gala_username: gala_username_opt.clone(),
                };

                verifying.set(true);
                verify_err.set(None);
                let dispatch = dispatch.clone();
                spawn(async move {
                    match verify_queue_launch(req).await {
                        Ok(res) => {
                            let ok = res.ok;
                            let host = res
                                .assigned_host
                                .clone()
                                .or_else(|| res.server_ip.clone());
                            let msg = res.message.clone().or_else(|| res.error.clone());
                            verify_result.set(Some(res));
                            if ok {
                                let body = match (host, msg) {
                                    (Some(addr), Some(m)) => format!("{m} ({addr})"),
                                    (Some(addr), None) => format!("Connect at: {addr}"),
                                    (None, Some(m)) => m,
                                    (None, None) => "Your free Beacon cloud server is starting!".into(),
                                };
                                dispatch
                                    .notify("Free Server Queued")
                                    .body(body)
                                    .info()
                                    .send();
                                let next_seq = refresh_seq.peek().wrapping_add(1);
                                refresh_seq.set(next_seq);
                            } else if let Some(m) = msg {
                                verify_err.set(Some(m));
                            }
                        }
                        Err(err) => {
                            verify_err.set(Some(err.to_string()));
                        }
                    }
                    verifying.set(false);
                });
            }
        };

        let mut cur_sw = *software_idx.read();
        if cur_sw >= SOFTWARE_OPTIONS.len() {
            cur_sw = 0;
        }
        let cur_ver = *version_idx.read();
        let ver_label = MC_VERSIONS.get(cur_ver).copied().unwrap_or("1.21.4").to_string();
        let ver_opts: Vec<String> = MC_VERSIONS.iter().map(|v| (*v).to_string()).collect();
        let is_verifying = *verifying.read();
        let verified_modal = verify_result.read().clone();
        let err_modal = verify_err.read().clone();
        let current_sub_preview = {
            let clean = normalize_subdomain(&subdomain.read());
            if clean.is_empty() {
                "my-server.galaclient.com".to_string()
            } else {
                format!("{clean}.galaclient.com")
            }
        };
        let mut submit_enter = submit_otp.clone();
        let mut submit_btn = submit_otp;

        OverlayPopup::new()
            .overlay_level(10)
            .on_close(move |()| show_setup_modal.set(false))
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::fill())
                    .center()
                    .child(
                        popup_surface(progress)
                            .width(Size::px(580.))
                            .max_height(Size::percent(88.))
                            .padding(Gaps::new_all(24.))
                            .spacing(14.)
                            .child(
                                rect()
                                    .horizontal()
                                    .content(Content::Flex)
                                    .width(Size::fill())
                                    .main_align(Alignment::SpaceBetween)
                                    .cross_align(Alignment::Center)
                                    .child(
                                        rect()
                                            .vertical()
                                            .width(Size::flex(1.0))
                                            .spacing(2.)
                                            .child(
                                                label()
                                                    .text("Configure Free Cloud Server")
                                                    .font_size(text_size(19.))
                                                    .font_weight(FontWeight::BOLD)
                                                    .color(colors::fg_strong()),
                                            )
                                            .child(
                                                label()
                                                    .text("Choose software, Minecraft version, and domain on galaclient.com")
                                                    .font_size(text_size(12.))
                                                    .color(colors::fg_secondary()),
                                            ),
                                    )
                                    .child(
                                        Button::new()
                                            .ghost()
                                            .small()
                                            .on_press(move |_| show_setup_modal.set(false))
                                            .child(Icon::new(IconType::XClose).size(16.)),
                                    ),
                            )
                            .child(
                                rect()
                                    .horizontal()
                                    .content(Content::Flex)
                                    .width(Size::fill())
                                    .spacing(12.)
                                    .child(
                                        rect()
                                            .vertical()
                                            .width(Size::flex(1.0))
                                            .spacing(5.)
                                            .child(
                                                label()
                                                    .text("Server Name")
                                                    .font_size(text_size(12.))
                                                    .color(colors::fg_secondary()),
                                            )
                                            .child(
                                                TextInput::new(server_name)
                                                    .width(Size::fill())
                                                    .placeholder("My Gala SMP"),
                                            ),
                                    )
                                    .child(
                                        rect()
                                            .vertical()
                                            .width(Size::flex(1.2))
                                            .spacing(5.)
                                            .child(
                                                label()
                                                    .text("Custom Subdomain")
                                                    .font_size(text_size(12.))
                                                    .color(colors::fg_secondary()),
                                            )
                                            .child(
                                                rect()
                                                    .horizontal()
                                                    .content(Content::Flex)
                                                    .width(Size::fill())
                                                    .spacing(6.)
                                                    .cross_align(Alignment::Center)
                                                    .child(
                                                        TextInput::new(subdomain)
                                                            .width(Size::flex(1.0))
                                                            .placeholder("my-smp"),
                                                    )
                                                    .child(hero_badge(".galaclient.com", BEACON_PURPLE)),
                                            ),
                                    ),
                            )
                            .child(
                                rect()
                                    .vertical()
                                    .width(Size::fill())
                                    .spacing(6.)
                                    .child(
                                        label()
                                            .text("Server Software")
                                            .font_size(text_size(12.))
                                            .color(colors::fg_secondary()),
                                    )
                                    .child({
                                        let mut row = rect()
                                            .horizontal()
                                            .content(Content::Flex)
                                            .width(Size::fill())
                                            .spacing(8.);
                                        for (idx, sw) in SOFTWARE_OPTIONS.iter().enumerate() {
                                            let active = cur_sw == idx;
                                            let mut btn = Button::new()
                                                .small()
                                                .width(Size::flex(1.0))
                                                .on_press(move |_| software_idx.set(idx));
                                            if active {
                                                btn = btn.primary();
                                            } else {
                                                btn = btn.secondary();
                                            }
                                            row = row.child(btn.text(*sw));
                                        }
                                        row
                                    }),
                            )
                            .child(
                                rect()
                                    .horizontal()
                                    .content(Content::Flex)
                                    .width(Size::fill())
                                    .spacing(12.)
                                    .cross_align(Alignment::End)
                                    .child(
                                        rect()
                                            .vertical()
                                            .width(Size::flex(1.0))
                                            .spacing(5.)
                                            .child(
                                                label()
                                                    .text("Minecraft Version")
                                                    .font_size(text_size(12.))
                                                    .color(colors::fg_secondary()),
                                            )
                                            .child(
                                                Dropdown::new(ver_label, ver_opts)
                                                    .width(Size::fill())
                                                    .height(Size::px(36.))
                                                    .outlined()
                                                    .on_select(move |idx| version_idx.set(idx)),
                                            ),
                                    )
                                    .child(
                                        rect()
                                            .vertical()
                                            .width(Size::flex(1.0))
                                            .padding(Gaps::new_symmetric(6., 0.))
                                            .child(checkbox_labeled(
                                                crossplay,
                                                "Java + Bedrock Crossplay",
                                            )),
                                    ),
                            )
                            .child(
                                rect()
                                    .horizontal()
                                    .content(Content::Flex)
                                    .width(Size::fill())
                                    .main_align(Alignment::SpaceBetween)
                                    .cross_align(Alignment::Center)
                                    .spacing(10.)
                                    .padding(Gaps::new_symmetric(10., 12.))
                                    .corner_radius(rounded(10.))
                                    .background(Color::from_argb(115, 0x21, 0x10, 0x54))
                                    .border(border_all_color(1., Color::from_argb(165, 0xF5, 0xB8, 0x41)))
                                    .child(
                                        rect()
                                            .vertical()
                                            .width(Size::flex(1.0))
                                            .spacing(2.)
                                            .child(
                                                label()
                                                    .text("Skip Queue + Get 1,000 FREE NexGems")
                                                    .font_size(text_size(12.5))
                                                    .font_weight(FontWeight::BOLD)
                                                    .color(GOLD_ACCENT),
                                            )
                                            .child(
                                                label()
                                                    .text("Upgrade to paid Beacon Hosting with code NEXUS20 for instant 24/7 uptime.")
                                                    .font_size(text_size(11.5))
                                                    .color(Color::from_argb(225, 226, 218, 255)),
                                            ),
                                    )
                                    .child(
                                        Button::new()
                                            .secondary()
                                            .small()
                                            .on_press(move |_| {
                                                let _ = open::that(&store_url_in_modal);
                                            })
                                            .child(Icon::new(IconType::Rocket02).size(12.))
                                            .text("20% Off"),
                                    ),
                            )
                            .child(
                                rect()
                                    .vertical()
                                    .width(Size::fill())
                                    .spacing(8.)
                                    .padding(Gaps::new_all(12.))
                                    .corner_radius(rounded(10.))
                                    .background(colors::component_bg())
                                    .border(border_all_color(1., colors::component_border()))
                                    .child(
                                        rect()
                                            .horizontal()
                                            .content(Content::Flex)
                                            .width(Size::fill())
                                            .main_align(Alignment::SpaceBetween)
                                            .cross_align(Alignment::Center)
                                            .child(
                                                label()
                                                    .text(format!("Preview Address: {current_sub_preview}"))
                                                    .font_size(text_size(12.))
                                                    .color(colors::fg_secondary()),
                                            )
                                            .child(
                                                Button::new()
                                                    .secondary()
                                                    .small()
                                                    .on_press(move |_| {
                                                        let _ = open::that(BEACON_QUEUE_URL);
                                                    })
                                                    .child(Icon::new(IconType::LinkExternal01).size(12.))
                                                    .text("1. Open Queue"),
                                            ),
                                    )
                                    .child(
                                        rect()
                                            .horizontal()
                                            .content(Content::Flex)
                                            .width(Size::fill())
                                            .spacing(8.)
                                            .cross_align(Alignment::Center)
                                            .child(
                                                TextInput::new(otp_code)
                                                    .width(Size::flex(1.0))
                                                    .placeholder("Enter 5-digit OTP from queue")
                                                    .on_submit(move |_| submit_enter()),
                                            )
                                            .child(
                                                Button::new()
                                                    .primary()
                                                    .enabled(!is_verifying)
                                                    .on_press(move |_| submit_btn())
                                                    .child(if is_verifying {
                                                        Spinner::new(14.).into_element()
                                                    } else {
                                                        Icon::new(IconType::Play).size(14.).into_element()
                                                    })
                                                    .text(if is_verifying {
                                                        "Starting..."
                                                    } else {
                                                        "2. Start Server"
                                                    }),
                                            ),
                                    ),
                            )
                            .maybe_child(verified_modal.and_then(|res| {
                                if !res.ok {
                                    return None;
                                }
                                let host = res
                                    .assigned_host
                                    .or(res.server_ip)
                                    .unwrap_or_else(|| "srv-beacon-1.galaclient.com:25565".to_string());
                                let host_copy = host.clone();
                                let dispatch_host = dispatch.clone();
                                let sw = res.software.unwrap_or_else(|| "Paper".to_string());
                                let ver = res.version.unwrap_or_else(|| "1.21.4".to_string());
                                Some(
                                    rect()
                                        .horizontal()
                                        .content(Content::Flex)
                                        .width(Size::fill())
                                        .main_align(Alignment::SpaceBetween)
                                        .cross_align(Alignment::Center)
                                        .padding(Gaps::new_symmetric(10., 12.))
                                        .corner_radius(rounded(10.))
                                        .background(BEACON_PURPLE_TINT)
                                        .border(border_all_color(1., BEACON_PURPLE_BORDER))
                                        .child(
                                            rect()
                                                .vertical()
                                                .width(Size::flex(1.0))
                                                .spacing(2.)
                                                .child(
                                                    label()
                                                        .text(format!("Ready ({sw} {ver})"))
                                                        .font_size(text_size(12.))
                                                        .color(Color::from_argb(230, 228, 218, 255)),
                                                )
                                                .child(
                                                    label()
                                                        .text(host)
                                                        .font_size(text_size(14.5))
                                                        .font_weight(FontWeight::BOLD)
                                                        .color(Color::WHITE),
                                                ),
                                        )
                                        .child(
                                            Button::new()
                                                .primary()
                                                .small()
                                                .on_press(move |_| {
                                                    let _ = Clipboard::set(host_copy.clone());
                                                    dispatch_host
                                                        .notify("Server Address Copied")
                                                        .body(host_copy.clone())
                                                        .info()
                                                        .send();
                                                })
                                                .child(Icon::new(IconType::Copy01).size(13.))
                                                .text("Copy"),
                                        )
                                        .into_element(),
                                )
                            }))
                            .maybe_child(err_modal.map(|err| {
                                rect()
                                    .horizontal()
                                    .content(Content::Flex)
                                    .width(Size::fill())
                                    .spacing(8.)
                                    .cross_align(Alignment::Center)
                                    .padding(Gaps::new_symmetric(9., 12.))
                                    .corner_radius(rounded(8.))
                                    .background(Color::from_argb(38, 239, 68, 68))
                                    .border(border_all_color(1., Color::from_argb(130, 239, 68, 68)))
                                    .child(Icon::new(IconType::AlertCircle).size(15.).color(colors::danger()))
                                    .child(
                                        label()
                                            .text(err)
                                            .width(Size::flex(1.0))
                                            .font_size(text_size(12.))
                                            .color(colors::danger()),
                                    )
                                    .into_element()
                            }))
                            .child(
                                rect()
                                    .horizontal()
                                    .width(Size::fill())
                                    .main_align(Alignment::End)
                                    .child(
                                        Button::new()
                                            .ghost()
                                            .small()
                                            .on_press(move |_| {
                                                let _ = open::that(BEACON_PORTAL_URL);
                                            })
                                            .text("Beacon Web Portal ->"),
                                    ),
                            ),
                    ),
            )
            .into_element()
    }
}

fn hero_badge(text: &str, bg: Color) -> Element {
    rect()
        .padding(Gaps::new_symmetric(4., 9.))
        .corner_radius(rounded(999.))
        .background(bg)
        .border(border_all_color(1., BEACON_PURPLE_BORDER))
        .child(
            label()
                .text(text.to_string())
                .font_size(text_size(10.5))
                .font_weight(FontWeight::SEMI_BOLD)
                .color(Color::WHITE),
        )
        .into_element()
}

fn spec_tile(title: &str, value: &str) -> Element {
    rect()
        .vertical()
        .width(Size::flex(1.0))
        .padding(Gaps::new_symmetric(12., 14.))
        .spacing(4.)
        .corner_radius(rounded(10.))
        .background(BEACON_PURPLE_TINT)
        .border(border_all_color(1., Color::from_argb(120, 0x7E, 0x57, 0xFF)))
        .child(
            label()
                .text(title.to_string())
                .font_size(text_size(11.))
                .color(Color::from_argb(200, 210, 200, 255)),
        )
        .child(
            label()
                .text(value.to_string())
                .font_size(text_size(13.5))
                .font_weight(FontWeight::SEMI_BOLD)
                .color(Color::WHITE),
        )
        .into_element()
}

fn plan_card(
    name: &'static str,
    subtitle: &'static str,
    ram: &'static str,
    bonus_line: &'static str,
    features: &[&'static str],
    featured: bool,
    cta_label: &'static str,
    store_url: String,
    free_launch: Option<EventHandler<()>>,
) -> Element {
    let mut feature_list = rect().vertical().width(Size::fill()).spacing(6.);
    for feat in features {
        feature_list = feature_list.child(
            rect()
                .horizontal()
                .width(Size::fill())
                .cross_align(Alignment::Center)
                .spacing(6.)
                .child(Icon::new(IconType::CheckCircle).size(13.).color(colors::brand()))
                .child(
                    label()
                        .text(*feat)
                        .font_size(text_size(12.))
                        .color(colors::fg_secondary()),
                ),
        );
    }

    rect()
        .vertical()
        .width(Size::flex(1.0))
        .padding(Gaps::new_all(18.))
        .spacing(10.)
        .corner_radius(rounded(14.))
        .background(if featured {
            Color::from_argb(145, 0x21, 0x10, 0x54)
        } else {
            colors::component_bg()
        })
        .border(border_all_color(
            if featured { 1.5 } else { 1. },
            if featured {
                BEACON_PURPLE_BORDER
            } else {
                colors::component_border()
            },
        ))
        .child(
            rect()
                .horizontal()
                .content(Content::Flex)
                .width(Size::fill())
                .main_align(Alignment::SpaceBetween)
                .cross_align(Alignment::Center)
                .child(
                    label()
                        .text(name)
                        .font_size(text_size(16.))
                        .font_weight(FontWeight::SEMI_BOLD)
                        .color(if featured {
                            Color::WHITE
                        } else {
                            colors::fg_strong()
                        }),
                )
                .child(hero_badge(ram, BEACON_PURPLE)),
        )
        .child(
            label()
                .text(bonus_line)
                .font_size(text_size(11.5))
                .font_weight(FontWeight::SEMI_BOLD)
                .color(GOLD_ACCENT),
        )
        .child(
            label()
                .text(subtitle)
                .font_size(text_size(12.))
                .color(if featured {
                    Color::from_argb(220, 224, 214, 255)
                } else {
                    colors::fg_secondary()
                }),
        )
        .child(feature_list)
        .maybe_child(free_launch.map(|on_free| {
            Button::new()
                .primary()
                .width(Size::fill())
                .on_press(move |_| on_free.call(()))
                .child(Icon::new(IconType::Play).size(13.))
                .text("Launch Free Setup")
                .into_element()
        }))
        .child(
            Button::new()
                .secondary()
                .width(Size::fill())
                .on_press(move |_| {
                    let _ = open::that(&store_url);
                })
                .child(Icon::new(IconType::Rocket02).size(13.))
                .text(cta_label),
        )
        .into_element()
}

fn sponsor_ad_card(
    tag: &'static str,
    title: &'static str,
    body: &'static str,
    cta: &'static str,
    url: String,
    highlighted: bool,
) -> Element {
    rect()
        .vertical()
        .width(Size::flex(1.0))
        .padding(Gaps::new_all(16.))
        .spacing(8.)
        .corner_radius(rounded(12.))
        .background(if highlighted {
            Color::from_argb(110, 0x21, 0x10, 0x54)
        } else {
            colors::component_bg()
        })
        .border(border_all_color(
            1.,
            if highlighted {
                BEACON_PURPLE_BORDER
            } else {
                colors::component_border()
            },
        ))
        .child(hero_badge(tag, if highlighted { BEACON_PURPLE } else { colors::ghost_overlay() }))
        .child(
            label()
                .text(title)
                .font_size(text_size(14.5))
                .font_weight(FontWeight::SEMI_BOLD)
                .color(colors::fg_strong()),
        )
        .child(
            label()
                .text(body)
                .font_size(text_size(12.))
                .color(colors::fg_secondary()),
        )
        .child(
            Button::new()
                .secondary()
                .small()
                .on_press(move |_| {
                    let _ = open::that(&url);
                })
                .child(Icon::new(IconType::LinkExternal01).size(12.))
                .text(cta),
        )
        .into_element()
}
