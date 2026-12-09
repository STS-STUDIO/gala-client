use std::collections::HashMap;
use std::io::Cursor;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use bytes::Bytes;
use freya::elements::image::{AspectRatio, ImageCover};
use freya::prelude::*;
use freya::router::RouterContext;
use image::AnimationDecoder;
use image::codecs::gif::GifDecoder;

use crate::components::{
    AssetImage, Avatar, Button, Icon, IconType, OVERLAY_BASE_LEVEL, OverlayPopup, popup_surface,
    use_popup_intro,
};
use crate::hooks::{
    GameEdition, use_active_cluster_id, use_bedrock_hub, use_current_account, use_dispatch,
    use_edition, try_default_account,
};
use crate::i18n::t;
use crate::routes::Route;
use crate::theme::{colors, rounded, text_size};
use crate::ui::border_all_color;

#[derive(Clone)]
struct DecodedFrame {
    key: String,
    bytes: Bytes,
    delay_ms: u64,
}

static AVATAR_FRAMES_CACHE: LazyLock<Mutex<HashMap<String, Vec<DecodedFrame>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

async fn fetch_and_decode_avatar(url: &str) -> Option<Vec<DecodedFrame>> {
    if let Ok(guard) = AVATAR_FRAMES_CACHE.lock()
        && let Some(cached) = guard.get(url)
    {
        return Some(cached.clone());
    }

    let raw: Vec<u8> = if let Some(b64) = url.strip_prefix("data:") {
        let (_, payload) = b64.split_once(";base64,")?;
        use base64::Engine as _;
        base64::engine::general_purpose::STANDARD.decode(payload).ok()?
    } else {
        oneclient_polyplus::api::download(url).await.ok()?.to_vec()
    };

    let mut frames_out = Vec::new();
    let is_gif = raw.starts_with(b"GIF87a") || raw.starts_with(b"GIF89a");
    if is_gif
        && let Ok(decoder) = GifDecoder::new(Cursor::new(&raw))
        && let Ok(decoded_frames) = decoder.into_frames().collect_frames()
    {
        for (idx, frame) in decoded_frames.into_iter().take(48).enumerate() {
            let (num, den) = frame.delay().numer_denom_ms();
            let ms = if den == 0 { 100 } else { (num / den).max(45) as u64 };
            let dyn_img = image::DynamicImage::ImageRgba8(frame.into_buffer()).thumbnail(128, 128);
            let mut png = Vec::new();
            if dyn_img
                .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
                .is_ok()
                && !png.is_empty()
            {
                frames_out.push(DecodedFrame {
                    key: format!("gala-avatar:{url}:f{idx}"),
                    bytes: Bytes::from(png),
                    delay_ms: ms,
                });
            }
        }
    }

    if frames_out.is_empty()
        && let Ok(img) = image::load_from_memory(&raw)
    {
        let thumb = img.thumbnail(128, 128);
        let mut png = Vec::new();
        if thumb
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .is_ok()
            && !png.is_empty()
        {
            frames_out.push(DecodedFrame {
                key: format!("gala-avatar:{url}:static"),
                bytes: Bytes::from(png),
                delay_ms: 0,
            });
        }
    }

    if frames_out.is_empty() {
        return None;
    }

    if let Ok(mut guard) = AVATAR_FRAMES_CACHE.lock() {
        guard.insert(url.to_string(), frames_out.clone());
    }
    Some(frames_out)
}

/// Renders the user's Gala Account avatar (supporting animated GIFs, WebP, PNG, JPG, and data URLs),
/// falling back gracefully to their Minecraft avatar or Gala emblem.
#[derive(PartialEq, Clone)]
pub struct GalaProfileAvatar {
    pub size: f32,
    pub radius: f32,
}

impl Component for GalaProfileAvatar {
    fn render(&self) -> impl IntoElement {
        let session = oneclient_polyplus::gala_account::load();
        let raw_url = session
            .as_ref()
            .and_then(|s| s.avatar_url.clone())
            .filter(|u| !u.trim().is_empty());

        let current_account = use_current_account();
        let fallback_uuid = try_default_account(&current_account).map(|a| a.id.to_string());

        let mut frames = use_state(Vec::<DecodedFrame>::new);
        let mut frame_idx = use_state(|| 0usize);

        let dep_url = raw_url.clone();
        use_side_effect_with_deps(&dep_url, move |url_opt| {
            frame_idx.set(0);
            let Some(url) = url_opt.clone() else {
                frames.set(Vec::new());
                return;
            };
            if let Ok(guard) = AVATAR_FRAMES_CACHE.lock()
                && let Some(cached) = guard.get(&url)
            {
                frames.set(cached.clone());
                return;
            }
            spawn(async move {
                if let Some(decoded) = fetch_and_decode_avatar(&url).await {
                    frames.set(decoded);
                }
            });
        });

        let frame_count = frames.read().len();
        use_side_effect_with_deps(&frame_count, move |&count| {
            if count <= 1 {
                return;
            }
            spawn(async move {
                loop {
                    let cur = *frame_idx.peek();
                    let list = frames.peek();
                    if list.len() <= 1 {
                        break;
                    }
                    let delay = list
                        .get(cur % list.len())
                        .map(|f| f.delay_ms.max(45))
                        .unwrap_or(90);
                    drop(list);
                    tokio::time::sleep(Duration::from_millis(delay)).await;
                    let len = frames.peek().len();
                    if len <= 1 {
                        break;
                    }
                    frame_idx.set((cur + 1) % len);
                }
            });
        });

        let cur_frames = frames.read();
        let radius = rounded(self.radius);

        if !cur_frames.is_empty() {
            let idx = *frame_idx.read() % cur_frames.len();
            let frame = cur_frames[idx].clone();
            return rect()
                .width(Size::px(self.size))
                .height(Size::px(self.size))
                .corner_radius(radius)
                .overflow(Overflow::Clip)
                .child(
                    ImageViewer::new((frame.key, frame.bytes))
                        .width(Size::fill())
                        .height(Size::fill())
                        .aspect_ratio(AspectRatio::Max)
                        .image_cover(ImageCover::Center),
                )
                .into_element();
        }

        if let Some(uuid) = fallback_uuid {
            return rect()
                .width(Size::px(self.size))
                .height(Size::px(self.size))
                .corner_radius(radius)
                .overflow(Overflow::Clip)
                .child(
                    Avatar::new(uuid)
                        .size(self.size)
                        .radius(self.radius),
                )
                .into_element();
        }

        rect()
            .width(Size::px(self.size))
            .height(Size::px(self.size))
            .corner_radius(radius)
            .overflow(Overflow::Clip)
            .center()
            .background(colors::component_bg())
            .child(AssetImage::new("gala-logo.png", (self.size * 0.72).max(14.)))
            .into_element()
    }
}

/// Interactive Gala Profile badge (with animated avatar & username) that opens a quick-action
/// hub linking straight to Mods/Addons, Wardrobe cosmetics, Gala Chat, and Gala Account settings.
#[derive(PartialEq)]
pub struct GalaProfilePill {
    pub over_art: bool,
}

impl Component for GalaProfilePill {
    fn render(&self) -> impl IntoElement {
        let mut hub_open = use_state(|| false);
        let mut hovered = use_state(|| false);
        let session = oneclient_polyplus::gala_account::load();

        let username = session
            .as_ref()
            .map(|s| s.gala_username.clone())
            .unwrap_or_else(|| t("oneclient.gala.sign_in").to_string());
        let gems = session.as_ref().map(|s| s.nexgems).unwrap_or(0);

        let bg = if *hovered.read() {
            if self.over_art {
                Color::from_argb(185, 22, 24, 34)
            } else {
                colors::ghost_overlay_hover()
            }
        } else if self.over_art {
            Color::from_argb(140, 16, 18, 26)
        } else {
            colors::ghost_overlay()
        };

        let border_col = if self.over_art {
            Color::from_argb(72, 255, 255, 255)
        } else {
            colors::component_border()
        };

        let text_col = if self.over_art {
            colors::on_art()
        } else {
            colors::fg_primary()
        };

        rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .height(Size::px(38.))
            .padding(Gaps::new(0., 12., 0., 6.))
            .spacing(8.)
            .corner_radius(rounded(10.))
            .background(bg)
            .border(border_all_color(1., border_col).alignment(BorderAlignment::Inner))
            .cursor(CursorIcon::Pointer)
            .on_pointer_enter(move |_| hovered.set(true))
            .on_pointer_leave(move |_| hovered.set(false))
            .on_press(move |_| hub_open.set(true))
            .child(GalaProfileAvatar {
                size: 26.,
                radius: 7.,
            })
            .child(
                rect()
                    .vertical()
                    .spacing(1.)
                    .child(
                        label()
                            .text(username)
                            .font_size(text_size(12.5))
                            .font_weight(FontWeight::SEMI_BOLD)
                            .max_lines(1)
                            .color(text_col),
                    )
                    .maybe_child(session.is_some().then(|| {
                        label()
                            .text(format!("{gems} NexGems · {}", t("oneclient.gala.profile")))
                            .font_size(text_size(10.))
                            .max_lines(1)
                            .color(if self.over_art {
                                colors::on_art_secondary()
                            } else {
                                colors::fg_secondary()
                            })
                            .into_element()
                    })),
            )
            .maybe_child(hub_open.read().then(|| {
                GalaProfileHubModal {
                    on_close: (move |()| hub_open.set(false)).into(),
                }
                .into_element()
            }))
            .into_element()
    }
}

#[derive(PartialEq)]
struct GalaProfileHubModal {
    on_close: EventHandler<()>,
}

impl Component for GalaProfileHubModal {
    fn render(&self) -> impl IntoElement {
        let intro = use_popup_intro();
        let dispatch = use_dispatch();
        let edition = use_edition();
        let active_java_id = *use_active_cluster_id().read();
        let bedrock_id = use_bedrock_hub().active_id;
        let session = oneclient_polyplus::gala_account::load();

        let on_close = self.on_close.clone();
        let outside = self.on_close.clone();
        let close_mods = self.on_close.clone();
        let close_wardrobe = self.on_close.clone();
        let close_chat = self.on_close.clone();
        let close_acc = self.on_close.clone();
        let close_x = self.on_close.clone();

        let display_name = session
            .as_ref()
            .map(|s| s.gala_username.clone())
            .unwrap_or_else(|| "Guest".to_string());
        let subtitle = session
            .as_ref()
            .map(|s| format!("{} NexGems · Connected to Gala Client", s.nexgems))
            .unwrap_or_else(|| "Sign in to sync your animated profile, Wardrobe & Gala Chat.".to_string());

        OverlayPopup::new()
            .overlay_level(OVERLAY_BASE_LEVEL + 1)
            .on_close(move |()| on_close.call(()))
            .child(
                rect()
                    .width(Size::window_percent(100.))
                    .height(Size::window_percent(100.))
                    .center()
                    .on_press(move |e: Event<PressEventData>| {
                        e.stop_propagation();
                        outside.call(());
                    })
                    .child(
                        popup_surface(intro)
                            .width(Size::px(380.))
                            .padding(Gaps::new_all(20.))
                            .spacing(14.)
                            .on_press(|e: Event<PressEventData>| e.stop_propagation())
                            .child(
                                rect()
                                    .horizontal()
                                    .width(Size::fill())
                                    .content(Content::Flex)
                                    .cross_align(Alignment::Center)
                                    .spacing(12.)
                                    .child(GalaProfileAvatar {
                                        size: 48.,
                                        radius: 12.,
                                    })
                                    .child(
                                        rect()
                                            .vertical()
                                            .width(Size::flex(1.0))
                                            .spacing(2.)
                                            .child(
                                                label()
                                                    .text(display_name.clone())
                                                    .font_size(text_size(18.))
                                                    .font_weight(FontWeight::BOLD)
                                                    .color(colors::fg_primary()),
                                            )
                                            .child(
                                                label()
                                                    .text(subtitle)
                                                    .font_size(text_size(12.))
                                                    .color(colors::fg_secondary()),
                                            ),
                                    )
                                    .child(
                                        Button::new()
                                            .ghost()
                                            .icon()
                                            .on_press(move |_| close_x.call(()))
                                            .child(Icon::new(IconType::XClose)),
                                    ),
                            )
                            .child(
                                rect()
                                    .vertical()
                                    .width(Size::fill())
                                    .spacing(8.)
                                    .child(
                                        Button::new()
                                            .primary()
                                            .width(Size::fill())
                                            .on_press(move |_| {
                                                close_mods.call(());
                                                if edition == GameEdition::Bedrock {
                                                    if !bedrock_id.is_empty() {
                                                        let _ = RouterContext::get().push(Route::BedrockCluster {
                                                            instance_id: bedrock_id.clone(),
                                                            tab: "addons".to_string(),
                                                        });
                                                    } else {
                                                        let _ = RouterContext::get().push(Route::Browser {
                                                            cluster_id: 0,
                                                            package_type: "texture".to_string(),
                                                            pick_cluster: false,
                                                        });
                                                    }
                                                } else if let Some(cid) = active_java_id {
                                                    let _ = RouterContext::get().push(Route::ClusterMods { cluster_id: cid });
                                                } else {
                                                    let _ = RouterContext::get().push(Route::Clusters {});
                                                }
                                            })
                                            .child(Icon::new(IconType::CodeSnippet02).size(15.))
                                            .text(t("oneclient.gala.mods")),
                                    )
                                    .child(
                                        Button::new()
                                            .secondary()
                                            .width(Size::fill())
                                            .on_press(move |_| {
                                                close_wardrobe.call(());
                                                let _ = RouterContext::get().push(Route::Wardrobe {});
                                            })
                                            .child(Icon::new(IconType::PaintPour).size(15.))
                                            .text(t("oneclient.gala.wardrobe")),
                                    )
                                    .child(
                                        Button::new()
                                            .secondary()
                                            .width(Size::fill())
                                            .on_press({
                                                let d = dispatch.clone();
                                                move |_| {
                                                    close_chat.call(());
                                                    d.toggle_social();
                                                }
                                            })
                                            .child(Icon::new(IconType::MessageTextSquare01).size(15.))
                                            .text(t("oneclient.gala.chat")),
                                    )
                                    .child(
                                        Button::new()
                                            .ghost()
                                            .width(Size::fill())
                                            .on_press(move |_| {
                                                close_acc.call(());
                                                let _ = RouterContext::get().push(Route::SettingsAccounts {});
                                            })
                                            .child(Icon::new(IconType::Users01).size(15.))
                                            .text(if session.is_some() {
                                                "Manage Gala Account"
                                            } else {
                                                t("oneclient.gala.sign_in")
                                            }),
                                    ),
                            ),
                    ),
            )
    }
}
