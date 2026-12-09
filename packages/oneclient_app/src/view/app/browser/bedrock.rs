use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use freya::prelude::*;
use freya::router::RouterContext;
use oneclient_content::packages::ProviderId;
use oneclient_core::game::bedrock::{
    BedrockCategoryItem, BedrockInstance, BedrockMarketDetail, BedrockMarketItem,
    BedrockPackItem, BedrockVersionFile, BedrockWorldItem, get_bedrock_market_detail,
    import_bedrock_package, install_bedrock_market_file, installed_bedrock_market_map,
    list_bedrock_market_categories, list_bedrock_override_versions, list_bedrock_packs,
    list_bedrock_worlds, remove_bedrock_market_install, resolve_bedrock_folder,
    search_bedrock_market,
};
use oneclient_core::settings::ViewLayout;

use crate::components::{
    ART_PREVIEW_EDGE, Button, Dropdown, Icon, IconType, Markdown, MarkdownStyle,
    OVERLAY_BASE_LEVEL, OverlayPopup, Pagination, ScrollArea, Segment, SegmentedControl, TabBar,
    TabItem, TextInput, bundled_asset_preview, popup_surface, use_popup_intro,
};
use crate::hooks::{use_bedrock_hub, use_debounced, use_dispatch, use_view_state};
use crate::i18n::t;
use crate::routes::Route;
use crate::theme::{colors, rounded, text_size};
use crate::ui::{border_all_color, fixed_grid, grid_columns_for_width};
use crate::utils::{abbreviate_number, format_size};

use super::package::gallery_panel;
use super::{InstallSource, PackageBanner, Thumbnail, installed_badge};

const PAGE_SIZE: usize = 24;
const VERSIONS_PAGE_SIZE: usize = 10;
const SCROLLBAR_GUTTER: f32 = 18.;
const CATEGORY_SIDEBAR_W: f32 = 196.;
const DETAIL_SIDEBAR_W: f32 = 280.;
const PROVIDER_LABELS_W: f32 = 680.;
const WIDE_SEARCH_W: f32 = 760.;
const SEARCH_W: f32 = 260.;
const SEARCH_COMPACT_W: f32 = 170.;
const CARD_H: f32 = 226.;
const BANNER_H: f32 = 74.;
const CARD_ICON: f32 = 46.;
const CARD_ICON_OVERHANG: f32 = 14.;
const MAX_CARD_W: f32 = 300.;
const LIST_ROW_H: f32 = 78.;
const GRID_SPACING: f32 = 16.;
const LIST_SPACING: f32 = 8.;
const SEARCH_DEBOUNCE_MS: u64 = 250;

#[derive(Clone)]
struct BedrockBrowseMemory {
    section: BrowseSection,
    provider: ProviderId,
    sort: BrowseSort,
    version_override: Option<String>,
    page: usize,
}

static BEDROCK_BROWSE_MEMORY: LazyLock<Mutex<BedrockBrowseMemory>> = LazyLock::new(|| {
    Mutex::new(BedrockBrowseMemory {
        section: BrowseSection::Addons,
        provider: ProviderId::CurseForge,
        sort: BrowseSort::Relevance,
        version_override: None,
        page: 0,
    })
});

#[derive(Clone, Copy, PartialEq, Eq)]
enum BrowseSection {
    Addons,
    Textures,
    Shaders,
    Worlds,
    Skins,
    Scripts,
    Installed,
}

impl BrowseSection {
    const ALL: [BrowseSection; 7] = [
        BrowseSection::Addons,
        BrowseSection::Textures,
        BrowseSection::Shaders,
        BrowseSection::Worlds,
        BrowseSection::Skins,
        BrowseSection::Scripts,
        BrowseSection::Installed,
    ];

    fn from_slug(slug: &str) -> Self {
        match slug {
            "texture" => Self::Textures,
            "shader" => Self::Shaders,
            "world" => Self::Worlds,
            "skin" => Self::Skins,
            "script" => Self::Scripts,
            "installed" => Self::Installed,
            _ => Self::Addons,
        }
    }

    fn slug(self) -> &'static str {
        match self {
            Self::Addons => "addon",
            Self::Textures => "texture",
            Self::Shaders => "shader",
            Self::Worlds => "world",
            Self::Skins => "skin",
            Self::Scripts => "script",
            Self::Installed => "installed",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Addons => t("oneclient.bedrock.browse.addons"),
            Self::Textures => t("oneclient.bedrock.browse.textures"),
            Self::Shaders => t("oneclient.bedrock.browse.addons"),
            Self::Worlds => t("oneclient.bedrock.browse.worlds"),
            Self::Skins => t("oneclient.bedrock.browse.skins"),
            Self::Scripts => t("oneclient.bedrock.browse.scripts"),
            Self::Installed => t("oneclient.bedrock.browse.installed"),
        }
    }

    fn tab_label(self) -> &'static str {
        match self {
            Self::Addons => t("oneclient.bedrock.tabs.addons"),
            Self::Textures => t("oneclient.bedrock.tabs.textures"),
            Self::Shaders => t("oneclient.bedrock.workspace.shaders"),
            Self::Worlds => t("oneclient.bedrock.tabs.worlds"),
            Self::Skins => t("oneclient.bedrock.tabs.skins"),
            Self::Scripts => t("oneclient.bedrock.tabs.scripts"),
            Self::Installed => t("oneclient.bedrock.tabs.installed"),
        }
    }

    fn type_singular(self) -> &'static str {
        match self {
            Self::Addons => "Addon",
            Self::Textures => "Texture Pack",
            Self::Shaders => "Shader",
            Self::Worlds => "World",
            Self::Skins => "Skin Pack",
            Self::Scripts => "Script",
            Self::Installed => "Pack",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BrowseSort {
    Relevance,
    Downloads,
    Newest,
    Updated,
}

impl BrowseSort {
    const ALL: [BrowseSort; 4] = [
        BrowseSort::Relevance,
        BrowseSort::Downloads,
        BrowseSort::Newest,
        BrowseSort::Updated,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Relevance => t("oneclient.browser.index.sort.relevance"),
            Self::Downloads => t("oneclient.browser.index.sort.downloads"),
            Self::Newest => t("oneclient.browser.index.sort.newest"),
            Self::Updated => t("oneclient.browser.index.sort.updated"),
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Relevance => "relevance",
            Self::Downloads => "downloads",
            Self::Newest => "newest",
            Self::Updated => "updated",
        }
    }
}

#[derive(PartialEq)]
pub struct BedrockBrowser;

impl Component for BedrockBrowser {
    fn render(&self) -> impl IntoElement {
        let hub = use_bedrock_hub();
        let dispatch = use_dispatch();

        let saved_mem = BEDROCK_BROWSE_MEMORY
            .lock()
            .ok()
            .map(|g| g.clone())
            .unwrap_or(BedrockBrowseMemory {
                section: BrowseSection::Addons,
                provider: ProviderId::CurseForge,
                sort: BrowseSort::Relevance,
                version_override: None,
                page: 0,
            });

        let mut section = use_state(move || saved_mem.section);
        let provider = use_state(move || saved_mem.provider);
        let query = use_state(String::new);
        let sort = use_state(move || saved_mem.sort);
        let mut selected_categories = use_state(Vec::<String>::new);
        let version_override = use_state(move || saved_mem.version_override);
        let mut page = use_state(move || saved_mem.page);
        let view_mode = use_view_state("browser.bedrock").layout;

        let mut picker_open = use_state(|| false);
        let mut picker_hovered = use_state(|| false);
        let mut override_open = use_state(|| false);
        let mut override_versions = use_state(Vec::<String>::new);

        let mut results = use_state(Vec::<BedrockMarketItem>::new);
        let mut total_count = use_state(|| 0usize);
        let mut settled_pages = use_state(|| Option::<usize>::None);
        let mut categories = use_state(Vec::<BedrockCategoryItem>::new);
        let mut loading = use_state(|| true);
        let installing_key = use_state(|| Option::<String>::None);

        let installed_map = use_state(installed_bedrock_market_map);
        let packs = use_state(list_bedrock_packs);
        let worlds = use_state(list_bedrock_worlds);
        let mut notice = use_state(|| Option::<String>::None);

        let mut grid_width = use_state(|| 0f32);
        let mut controls_width = use_state(|| 0f32);
        let mut container_width = use_state(|| 1200f32);

        use_side_effect(move || {
            let mem = BedrockBrowseMemory {
                section: *section.read(),
                provider: *provider.read(),
                sort: *sort.read(),
                version_override: version_override.read().clone(),
                page: *page.read(),
            };
            if let Ok(mut guard) = BEDROCK_BROWSE_MEMORY.lock() {
                *guard = mem;
            }
        });

        use_hook(move || {
            spawn(async move {
                if let Ok(Ok(vers)) =
                    tokio::spawn(async { list_bedrock_override_versions().await }).await
                {
                    override_versions.set(vers);
                }
            });
        });

        let debounced_query = use_debounced(
            query.read().clone(),
            Duration::from_millis(SEARCH_DEBOUNCE_MS),
        );

        let cur_section = *section.read();
        let cur_provider = *provider.read();
        let cur_query = debounced_query.read().clone();
        let cur_sort = *sort.read();
        let cur_cats = selected_categories.read().clone();
        let cur_ver = version_override.read().clone();
        let cur_page = *page.read();

        // Reset page cleanly whenever search criteria change
        let signature = format!(
            "{:?}|{:?}|{}|{}|{}|{:?}",
            cur_section.slug(),
            cur_provider,
            cur_query.trim().to_ascii_lowercase(),
            cur_cats.join(","),
            cur_ver.as_deref().unwrap_or(""),
            cur_sort.key()
        );
        let mut last_sig = use_state(|| signature.clone());
        if *last_sig.peek() != signature {
            last_sig.set(signature);
            if *page.peek() != 0 {
                page.set(0);
            }
        }

        // Load categories on provider / section switch
        let cat_deps = (cur_provider, cur_section.slug());
        use_side_effect_with_deps(&cat_deps, move |(prov, sec_slug)| {
            if *sec_slug == "installed" {
                categories.set(Vec::new());
                return;
            }
            let prov = *prov;
            let slug = sec_slug.to_string();
            spawn(async move {
                if let Ok(Ok(list)) = tokio::spawn(async move {
                    list_bedrock_market_categories(prov, &slug).await
                })
                .await
                {
                    categories.set(list);
                }
            });
        });

        // Search results fetch
        let fetch_deps = (
            cur_section,
            cur_provider,
            cur_query.clone(),
            cur_sort,
            cur_cats.clone(),
            cur_ver.clone(),
            cur_page,
        );
        use_side_effect_with_deps(&fetch_deps, move |(sec, prov, q, s, cats, ver, pg)| {
            if *sec == BrowseSection::Installed {
                loading.set(false);
                return;
            }
            let slug = sec.slug().to_string();
            let prov = *prov;
            let q = q.clone();
            let sort_key = s.key().to_string();
            let cats = cats.clone();
            let ver = ver.clone();
            let index = *pg * PAGE_SIZE;
            loading.set(true);
            spawn(async move {
                let res = tokio::spawn(async move {
                    search_bedrock_market(
                        prov,
                        &slug,
                        &q,
                        &cats,
                        ver.as_deref(),
                        &sort_key,
                        index,
                        PAGE_SIZE,
                    )
                    .await
                })
                .await
                .ok();
                match res {
                    Some(Ok((items, total))) => {
                        results.set(items);
                        total_count.set(total);
                        settled_pages.set((total > 0).then(|| total.div_ceil(PAGE_SIZE).max(1)));
                    }
                    Some(Err(err)) => {
                        notice.set(Some(format!("Marketplace search error: {err}")));
                    }
                    None => {}
                }
                loading.set(false);
            });
        });

        let active_inst = hub
            .instances
            .iter()
            .find(|i| i.id == hub.active_id)
            .or_else(|| hub.instances.first())
            .cloned();
        let active_label = active_inst
            .as_ref()
            .map(|i| format!("{} · {}", i.name, i.version))
            .unwrap_or_else(|| "Gala Client · Bedrock".to_string());

        let measured_w = *container_width.read();
        let show_sidebar = measured_w <= 0. || measured_w >= 740.;
        let cols = grid_columns_for_width(
            (*grid_width.read() - SCROLLBAR_GUTTER).max(0.),
            MAX_CARD_W,
            GRID_SPACING,
        );
        let mode = *view_mode.read();
        let items = results.read().clone();
        let total = *total_count.read();
        let pending = *loading.read();
        let pages = if pending {
            *settled_pages.read()
        } else {
            (total > 0).then(|| total.div_ceil(PAGE_SIZE).max(1))
        };
        let inst_map = installed_map.read().clone();

        let tab_items = BrowseSection::ALL.map(|sec| {
            TabItem::new(sec.tab_label(), cur_section == sec).on_press(move |_| {
                section.set(sec);
                selected_categories.set(Vec::new());
                page.set(0);
            })
        });

        let measured_ctrl = *controls_width.read();
        let show_provider_labels = measured_ctrl == 0. || measured_ctrl >= PROVIDER_LABELS_W;
        let search_width = if measured_ctrl == 0. || measured_ctrl >= WIDE_SEARCH_W {
            SEARCH_W
        } else {
            SEARCH_COMPACT_W
        };

        let header = rect()
            .horizontal()
            .width(Size::fill())
            .cross_align(Alignment::End)
            .spacing(12.)
            .content(Content::Flex)
            .on_sized(move |e: Event<SizedEventData>| {
                let w = e.data().area.width();
                if (w - *controls_width.peek()).abs() > 0.5 {
                    controls_width.set(w);
                }
            })
            .child(
                rect()
                    .vertical()
                    .spacing(10.)
                    .child(
                        label()
                            .text(cur_section.title())
                            .font_size(text_size(32.))
                            .font_weight(FontWeight::BOLD)
                            .color(colors::fg_primary()),
                    )
                    .child(
                        rect()
                            .horizontal()
                            .cross_align(Alignment::End)
                            .spacing(8.)
                            .child(
                                rect().margin(Gaps::new(4., 0., 0., 0.)).child(
                                    rect()
                                        .horizontal()
                                        .width(Size::px(240.))
                                        .height(Size::px(28.))
                                        .content(Content::Flex)
                                        .cross_align(Alignment::Center)
                                        .spacing(8.)
                                        .padding(Gaps::new_symmetric(0., 10.))
                                        .corner_radius(rounded(6.))
                                        .background(if *picker_hovered.read() {
                                            colors::ghost_overlay_hover()
                                        } else {
                                            colors::ghost_overlay()
                                        })
                                        .cursor(CursorIcon::Pointer)
                                        .on_pointer_enter(move |_| picker_hovered.set(true))
                                        .on_pointer_leave(move |_| picker_hovered.set(false))
                                        .on_press(move |_| picker_open.set(true))
                                        .child(
                                            label()
                                                .text(active_label)
                                                .font_size(text_size(12.))
                                                .width(Size::flex(1.))
                                                .max_lines(1)
                                                .text_overflow(TextOverflow::Ellipsis)
                                                .color(colors::fg_primary()),
                                        )
                                        .child(
                                            Icon::new(IconType::ChevronDown)
                                                .size(13.)
                                                .color(colors::fg_secondary()),
                                        ),
                                ),
                            )
                            .child({
                                let btn = Button::new()
                                    .small()
                                    .height(Size::px(28.))
                                    .padding(Gaps::new_symmetric(0., 10.))
                                    .on_press(move |_| override_open.set(true))
                                    .child(
                                        Icon::new(IconType::Sliders04)
                                            .size(12.)
                                            .color(colors::fg_primary()),
                                    );
                                match &cur_ver {
                                    Some(v) => btn.primary().text(v.clone()),
                                    None => btn.secondary().text(t("oneclient.bedrock.overrides")),
                                }
                            }),
                    ),
            )
            .child(rect().width(Size::flex(1.0)))
            .child(
                SegmentedControl::new(provider)
                    .no_tint()
                    .segments(ProviderId::REMOTE_PROVIDERS.iter().map(move |prov| {
                        let seg = Segment::new(*prov).icon(IconType::from(*prov));
                        if show_provider_labels {
                            seg.label(prov.to_string())
                        } else {
                            seg
                        }
                    }))
                    .into_element(),
            )
            .child(
                TextInput::new(query)
                    .search()
                    .clearable()
                    .width(Size::px(search_width))
                    .placeholder(t("oneclient.browser.index.search"))
                    .leading(
                        Icon::new(IconType::SearchMd)
                            .size(14.)
                            .color(colors::fg_secondary())
                            .into_element(),
                    ),
            );

        let category_sidebar = rect()
            .vertical()
            .width(Size::fill())
            .height(Size::flex(1.0))
            .spacing(8.)
            .child(
                label()
                    .text("CATEGORIES")
                    .font_size(text_size(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .letter_spacing(1.4)
                    .color(colors::fg_secondary()),
            )
            .child(
                ScrollArea::new()
                    .width(Size::fill())
                    .height(Size::flex(1.0))
                    .children([rect()
                        .vertical()
                        .width(Size::fill())
                        .spacing(1.)
                        .children(categories.read().iter().map(|cat| {
                            let ckey = cat.key.clone();
                            let clabel = cat.label.clone();
                            let is_sel = selected_categories.read().contains(&ckey);
                            category_row_btn(clabel, is_sel, move || {
                                let mut cur = selected_categories.read().clone();
                                if let Some(idx) = cur.iter().position(|k| k == &ckey) {
                                    cur.remove(idx);
                                } else {
                                    cur.push(ckey.clone());
                                }
                                selected_categories.set(cur);
                            })
                        }))
                        .into_element()]),
            );

        let sort_labels: Vec<String> = BrowseSort::ALL
            .iter()
            .map(|s| s.label().to_string())
            .collect();

        let summary = match (pending, pages) {
            (false, Some(pages)) => format!(
                "{} results · page {} of {}",
                abbreviate_number(total as u64),
                cur_page + 1,
                pages
            ),
            _ => String::new(),
        };

        let results_toolbar = rect()
            .horizontal()
            .width(Size::fill())
            .cross_align(Alignment::Center)
            .spacing(8.)
            .content(Content::Flex)
            .child(
                label()
                    .text(summary)
                    .font_size(text_size(12.))
                    .color(colors::fg_primary().with_a(140)),
            )
            .child(rect().width(Size::flex(1.0)))
            .child(
                Dropdown::new(cur_sort.label().to_string(), sort_labels)
                    .width(Size::px(132.))
                    .height(Size::px(30.))
                    .leading(
                        Icon::new(IconType::Sliders04)
                            .size(13.)
                            .color(colors::fg_secondary()),
                    )
                    .on_select(move |idx: usize| {
                        if let Some(&s) = BrowseSort::ALL.get(idx) {
                            let mut sort = sort;
                            sort.set(s);
                        }
                    }),
            )
            .child(
                SegmentedControl::new(view_mode)
                    .equal_width(30.)
                    .icon_size(15.)
                    .segment(Segment::new(ViewLayout::Grid).icon(IconType::DotsGrid))
                    .segment(Segment::new(ViewLayout::List).icon(IconType::LayoutTop)),
            );

        let sa = ScrollArea::new()
            .reset_key(cur_page as u64)
            .padding(Gaps::new(0., SCROLLBAR_GUTTER, 0., 0.));

        let sec_slug = cur_section.slug().to_string();
        let results_area: Element = if !items.is_empty() {
            match mode {
                ViewLayout::Grid => {
                    let rows: Vec<Vec<BedrockMarketItem>> =
                        items.chunks(cols).map(|c| c.to_vec()).collect();
                    sa.lazy(rows.len(), CARD_H, GRID_SPACING, move |row_idx| {
                        let row = rows[row_idx].clone();
                        let fill = cols.saturating_sub(row.len());
                        rect()
                            .horizontal()
                            .width(Size::fill())
                            .height(Size::px(CARD_H))
                            .spacing(GRID_SPACING)
                            .content(Content::Flex)
                            .children(row.into_iter().map(|item| {
                                let installed_ver =
                                    inst_map.get(&(item.provider, item.id.clone())).cloned();
                                BedrockPackageCard {
                                    item,
                                    section_slug: sec_slug.clone(),
                                    installed_ver,
                                    installing_key,
                                    installed_map,
                                    packs,
                                    worlds,
                                    notice,
                                }
                                .into_element()
                            }))
                            .maybe(fill > 0, move |mut el| {
                                for _ in 0..fill {
                                    el = el.child(rect().width(Size::flex(1.0)));
                                }
                                el
                            })
                            .into_element()
                    })
                    .into_element()
                }
                ViewLayout::List => sa
                    .lazy(items.len(), LIST_ROW_H, LIST_SPACING, move |idx| {
                        let item = items[idx].clone();
                        let installed_ver =
                            inst_map.get(&(item.provider, item.id.clone())).cloned();
                        BedrockListRow {
                            item,
                            section_slug: sec_slug.clone(),
                            installed_ver,
                            installing_key,
                            installed_map,
                            packs,
                            worlds,
                            notice,
                        }
                        .into_element()
                    })
                    .into_element(),
            }
        } else if pending {
            rect()
                .width(Size::fill())
                .height(Size::fill())
                .center()
                .child(
                    label()
                        .text("Searching Bedrock catalog...")
                        .font_size(text_size(14.))
                        .color(colors::fg_secondary()),
                )
                .into_element()
        } else {
            rect()
                .width(Size::fill())
                .height(Size::fill())
                .center()
                .child(
                    label()
                        .text("No Bedrock content matched your filters.")
                        .font_size(text_size(14.))
                        .color(colors::fg_secondary()),
                )
                .into_element()
        };

        rect()
            .vertical()
            .width(Size::fill())
            .height(Size::fill())
            .overflow(Overflow::Clip)
            .padding(Gaps::new(0., 40., 36., 40.))
            .spacing(18.)
            .on_sized(move |e: Event<SizedEventData>| {
                let w = e.data().area.width();
                if (w - *container_width.peek()).abs() > 1. {
                    container_width.set(w);
                }
            })
            .child(header)
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .height(Size::px(38.))
                    .cross_align(Alignment::Center)
                    .border(
                        Border::new()
                            .fill(colors::component_border())
                            .width(BorderWidth {
                                top: 0.,
                                right: 0.,
                                bottom: 1.,
                                left: 0.,
                            }),
                    )
                    .child(
                        ScrollArea::new()
                            .horizontal(760.)
                            .width(Size::fill())
                            .height(Size::fill())
                            .show_scrollbar(false)
                            .child(
                                TabBar::new()
                                    .width(Size::auto())
                                    .height(Size::fill())
                                    .spacing(22.)
                                    .font_size(text_size(13.))
                                    .tabs(tab_items),
                            ),
                    ),
            )
            .maybe_child(notice.read().clone().map(|msg| {
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .padding(Gaps::new_symmetric(8., 12.))
                    .corner_radius(rounded(10.))
                    .background(colors::page_elevated())
                    .border(border_all_color(1., colors::brand()))
                    .main_align(Alignment::SpaceBetween)
                    .cross_align(Alignment::Center)
                    .child(
                        label()
                            .text(msg)
                            .font_size(text_size(12.5))
                            .color(colors::fg_primary()),
                    )
                    .child(
                        Button::new()
                            .ghost()
                            .small()
                            .on_press(move |_| notice.set(None))
                            .text("Dismiss"),
                    )
            }))
            .child(if cur_section == BrowseSection::Installed {
                installed_content_view(packs, worlds, notice)
            } else {
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .height(Size::flex(1.0))
                    .content(Content::Flex)
                    .spacing(24.)
                    .maybe_child(show_sidebar.then(|| {
                        rect()
                            .vertical()
                            .width(Size::px(CATEGORY_SIDEBAR_W))
                            .height(Size::fill())
                            .child(category_sidebar)
                    }))
                    .child(
                        rect()
                            .vertical()
                            .content(Content::Flex)
                            .width(Size::flex(1.0))
                            .height(Size::fill())
                            .spacing(12.)
                            .child(results_toolbar)
                            .child(
                                rect()
                                    .width(Size::fill())
                                    .height(Size::flex(1.0))
                                    .on_sized(move |e: Event<SizedEventData>| {
                                        let w = e.data().area.width();
                                        if (w - *grid_width.peek()).abs() > 0.5 {
                                            grid_width.set(w);
                                        }
                                    })
                                    .child(results_area),
                            )
                            .maybe_child(pages.map(|p| {
                                Pagination::new(page, p)
                                    .enabled(!pending)
                                    .into_element()
                            })),
                    )
                    .into_element()
            })
            .maybe_child(picker_open.read().then(|| {
                BedrockPickerModal {
                    instances: hub.instances.clone(),
                    active_id: hub.active_id.clone(),
                    on_close: (move |()| picker_open.set(false)).into(),
                    on_pick: {
                        let dispatch = dispatch.clone();
                        (move |id: String| {
                            dispatch.select_bedrock_instance(id);
                            picker_open.set(false);
                        })
                        .into()
                    },
                }
                .into_element()
            }))
            .maybe_child(override_open.read().then(|| {
                BedrockOverrideModal {
                    versions: override_versions.read().clone(),
                    current: cur_ver.clone(),
                    on_close: (move |()| override_open.set(false)).into(),
                    on_apply: (move |v: Option<String>| {
                        let mut version_override = version_override;
                        version_override.set(v);
                        override_open.set(false);
                    })
                    .into(),
                }
                .into_element()
            }))
            .into_element()
    }
}

#[derive(PartialEq)]
struct BedrockPackageCard {
    item: BedrockMarketItem,
    section_slug: String,
    installed_ver: Option<String>,
    installing_key: State<Option<String>>,
    installed_map: State<HashMap<(ProviderId, String), String>>,
    packs: State<Vec<BedrockPackItem>>,
    worlds: State<Vec<BedrockWorldItem>>,
    notice: State<Option<String>>,
}

impl Component for BedrockPackageCard {
    fn render(&self) -> impl IntoElement {
        let banner = match self.item.banner_url.clone() {
            Some(url) => PackageBanner::new(Some(url), BANNER_H).sharp(),
            None => PackageBanner::new(self.item.icon_url.clone(), BANNER_H),
        };
        let prov = self.item.provider;
        let id_open = self.item.id.clone();
        let sec_open = self.section_slug.clone();

        rect()
            .vertical()
            .width(Size::flex(1.0))
            .height(Size::px(CARD_H))
            .corner_radius(rounded(8.))
            .background(colors::component_bg())
            .border(border_all_color(1., colors::component_border()))
            .overflow(Overflow::Clip)
            .cursor(CursorIcon::Pointer)
            .on_press(move |_| {
                let _ = RouterContext::get().push(Route::BedrockPackage {
                    section: sec_open.clone(),
                    provider: prov as u8,
                    project_id: id_open.clone(),
                });
            })
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::px(BANNER_H))
                    .overflow(Overflow::Clip)
                    .child(banner.backdrop_only()),
            )
            .child(
                rect()
                    .position(
                        Position::new_absolute()
                            .top(BANNER_H - CARD_ICON + CARD_ICON_OVERHANG)
                            .left(14.),
                    )
                    .layer(Layer::Relative(7))
                    .child(Thumbnail::new(self.item.icon_url.clone(), CARD_ICON).radius(6.)),
            )
            .child(
                rect()
                    .vertical()
                    .width(Size::fill())
                    .height(Size::flex(1.0))
                    .padding(Gaps::new(CARD_ICON_OVERHANG + 6., 14., 12., 14.))
                    .main_align(Alignment::SpaceBetween)
                    .child(
                        rect()
                            .vertical()
                            .width(Size::fill())
                            .spacing(6.)
                            .child(
                                label()
                                    .text(self.item.name.clone())
                                    .font_size(text_size(14.))
                                    .font_weight(FontWeight::SEMI_BOLD)
                                    .max_lines(1)
                                    .text_overflow(TextOverflow::Ellipsis)
                                    .color(colors::fg_primary()),
                            )
                            .child(
                                rect()
                                    .horizontal()
                                    .cross_align(Alignment::Center)
                                    .spacing(5.)
                                    .child(
                                        label()
                                            .text(format!(
                                                "by {} · {} downloads",
                                                self.item.author,
                                                abbreviate_number(self.item.downloads)
                                            ))
                                            .font_size(text_size(10.))
                                            .max_lines(1)
                                            .color(colors::fg_primary().with_a(140)),
                                    )
                                    .child(Icon::new(prov).size(11.)),
                            )
                            .child(
                                label()
                                    .text(self.item.summary.clone())
                                    .font_size(text_size(11.))
                                    .line_height(1.45)
                                    .max_lines(2)
                                    .width(Size::fill())
                                    .color(colors::fg_primary().with_a(184)),
                            ),
                    )
                    .child(bedrock_install_button(
                        &self.item,
                        &self.section_slug,
                        self.installed_ver.is_some(),
                        self.installing_key,
                        self.installed_map,
                        self.packs,
                        self.worlds,
                        self.notice,
                        true,
                    )),
            )
    }
}

#[derive(PartialEq)]
struct BedrockListRow {
    item: BedrockMarketItem,
    section_slug: String,
    installed_ver: Option<String>,
    installing_key: State<Option<String>>,
    installed_map: State<HashMap<(ProviderId, String), String>>,
    packs: State<Vec<BedrockPackItem>>,
    worlds: State<Vec<BedrockWorldItem>>,
    notice: State<Option<String>>,
}

impl Component for BedrockListRow {
    fn render(&self) -> impl IntoElement {
        let prov = self.item.provider;
        let id_open = self.item.id.clone();
        let sec_open = self.section_slug.clone();

        rect()
            .horizontal()
            .width(Size::fill())
            .height(Size::px(LIST_ROW_H))
            .cross_align(Alignment::Center)
            .spacing(12.)
            .padding(Gaps::new_all(16.))
            .corner_radius(rounded(8.))
            .background(colors::component_bg())
            .border(border_all_color(1., colors::component_border()))
            .overflow(Overflow::Clip)
            .content(Content::Flex)
            .cursor(CursorIcon::Pointer)
            .on_press(move |_| {
                let _ = RouterContext::get().push(Route::BedrockPackage {
                    section: sec_open.clone(),
                    provider: prov as u8,
                    project_id: id_open.clone(),
                });
            })
            .child(Thumbnail::new(self.item.icon_url.clone(), 48.).radius(6.))
            .child(
                rect()
                    .vertical()
                    .width(Size::flex(1.0))
                    .spacing(3.)
                    .child(
                        rect()
                            .horizontal()
                            .cross_align(Alignment::Center)
                            .spacing(6.)
                            .child(
                                label()
                                    .text(self.item.name.clone())
                                    .font_size(text_size(15.))
                                    .font_weight(FontWeight::SEMI_BOLD)
                                    .max_lines(1)
                                    .color(colors::fg_primary()),
                            )
                            .child(
                                label()
                                    .text(format!("by {}", self.item.author))
                                    .font_size(text_size(10.))
                                    .max_lines(1)
                                    .color(colors::fg_primary().with_a(140)),
                            )
                            .child(Icon::new(prov).size(12.)),
                    )
                    .child(
                        label()
                            .text(self.item.summary.clone())
                            .font_size(text_size(11.))
                            .max_lines(2)
                            .width(Size::fill())
                            .color(colors::fg_primary().with_a(184)),
                    ),
            )
            .child(
                rect()
                    .horizontal()
                    .cross_align(Alignment::Center)
                    .spacing(4.)
                    .child(
                        Icon::new(IconType::Download01)
                            .size(12.)
                            .color(colors::fg_secondary()),
                    )
                    .child(
                        label()
                            .text(abbreviate_number(self.item.downloads))
                            .font_size(text_size(11.))
                            .color(colors::fg_secondary()),
                    ),
            )
            .child(bedrock_install_button(
                &self.item,
                &self.section_slug,
                self.installed_ver.is_some(),
                self.installing_key,
                self.installed_map,
                self.packs,
                self.worlds,
                self.notice,
                false,
            ))
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_market_install(
    key: String,
    provider: ProviderId,
    pid: String,
    vid: Option<String>,
    dl: Option<String>,
    fname: Option<String>,
    slug: String,
    sec: String,
    web: Option<String>,
    mut installing_key: State<Option<String>>,
    mut installed_map: State<HashMap<(ProviderId, String), String>>,
    mut packs: State<Vec<BedrockPackItem>>,
    mut worlds: State<Vec<BedrockWorldItem>>,
    mut notice: State<Option<String>>,
) {
    let display = fname.as_deref().unwrap_or(&slug).to_string();
    let events = crate::launcher::state()
        .ok()
        .map(|s| s.services.events.clone());
    let task_id = uuid::Uuid::new_v4();
    if let Some(ev) = &events {
        ev.progress(task_id, format!("Downloading {display}..."), 20, 100);
    }
    installing_key.set(Some(key));
    spawn(async move {
        let res = tokio::spawn(async move {
            install_bedrock_market_file(
                provider,
                &pid,
                vid.as_deref(),
                dl.as_deref(),
                fname.as_deref(),
                &slug,
                &sec,
            )
            .await
        })
        .await
        .map_err(|e| e.to_string())
        .and_then(|r| r);

        match res {
            Ok(msg) => {
                if let Some(ev) = &events {
                    ev.finish_progress(task_id, format!("Installed {display}"), &msg);
                }
                installed_map.set(installed_bedrock_market_map());
                packs.set(list_bedrock_packs());
                worlds.set(list_bedrock_worlds());
                notice.set(Some(msg));
            }
            Err(err) => {
                if let Some(ev) = &events {
                    ev.fail_progress(task_id, format!("Install failed: {display}"), &err);
                }
                notice.set(Some(err));
                if let Some(u) = web {
                    let _ = open::that(&u);
                }
            }
        }
        installing_key.set(None);
    });
}

#[allow(clippy::too_many_arguments)]
fn bedrock_install_button(
    item: &BedrockMarketItem,
    section_slug: &str,
    is_installed: bool,
    installing_key: State<Option<String>>,
    installed_map: State<HashMap<(ProviderId, String), String>>,
    packs: State<Vec<BedrockPackItem>>,
    worlds: State<Vec<BedrockWorldItem>>,
    notice: State<Option<String>>,
    full_width: bool,
) -> Element {
    let key = format!("{:?}:{}", item.provider, item.id);
    let busy = installing_key.read().as_deref() == Some(key.as_str());

    if is_installed {
        return rect()
            .width(if full_width { Size::fill() } else { Size::auto() })
            .height(Size::px(28.))
            .center()
            .child(installed_badge(InstallSource::Manual, 11.5))
            .into_element();
    }

    let prov = item.provider;
    let pid = item.id.clone();
    let vid = item.latest_version_id.clone();
    let dl = item.download_url.clone();
    let fname = item.file_name.clone();
    let slug = item.slug.clone();
    let sec = section_slug.to_string();
    let web_fallback = item.website_url.clone();

    Button::new()
        .primary()
        .small()
        .height(Size::px(28.))
        .width(if full_width { Size::fill() } else { Size::px(90.) })
        .enabled(!busy)
        .on_press(move |e: Event<PressEventData>| {
            e.stop_propagation();
            spawn_market_install(
                key.clone(),
                prov,
                pid.clone(),
                vid.clone(),
                dl.clone(),
                fname.clone(),
                slug.clone(),
                sec.clone(),
                web_fallback.clone(),
                installing_key,
                installed_map,
                packs,
                worlds,
                notice,
            );
        })
        .child(Icon::new(IconType::Plus).size(12.))
        .text(if busy { "Installing..." } else { "Install" })
        .into_element()
}

#[allow(clippy::too_many_arguments)]
fn render_project_detail(
    provider: ProviderId,
    project_id: &str,
    section: BrowseSection,
    detail_state: Option<Result<BedrockMarketDetail, String>>,
    loading: bool,
    mut detail_tab: State<usize>,
    detail_versions_page: State<usize>,
    installing_key: State<Option<String>>,
    inst_map: &HashMap<(ProviderId, String), String>,
    mut installed_map: State<HashMap<(ProviderId, String), String>>,
    mut packs: State<Vec<BedrockPackItem>>,
    mut worlds: State<Vec<BedrockWorldItem>>,
    mut notice: State<Option<String>>,
) -> Element {
    if loading {
        return rect()
            .width(Size::fill())
            .height(Size::flex(1.0))
            .center()
            .child(
                label()
                    .text("Loading Bedrock package details...")
                    .font_size(text_size(14.))
                    .color(colors::fg_secondary()),
            )
            .into_element();
    }

    let detail = match detail_state {
        Some(Ok(d)) => d,
        Some(Err(err)) => {
            return rect()
                .width(Size::fill())
                .height(Size::flex(1.0))
                .center()
                .child(
                    label()
                        .text(format!("Failed to load package details: {err}"))
                        .font_size(text_size(13.))
                        .color(colors::danger()),
                )
                .into_element();
        }
        None => return rect().into_element(),
    };

    let installed_ver = inst_map.get(&(provider, project_id.to_string())).cloned();
    let has_gallery = !detail.gallery.is_empty();
    let mut active_tab = *detail_tab.read();
    if active_tab == 2 && !has_gallery {
        active_tab = 0;
        detail_tab.set(0);
    }

    let tabs_bar = {
        let mut sc = SegmentedControl::new(detail_tab)
            .height(36.)
            .segment(Segment::new(0usize).label("About"))
            .segment(Segment::new(1usize).label("Versions"));
        if has_gallery {
            sc = sc.segment(Segment::new(2usize).label("Gallery"));
        }
        sc
    };

    let latest_file = detail.versions.first().cloned();
    let primary_install_key = format!("{provider:?}:{}", detail.id);
    let primary_busy = installing_key.read().as_deref() == Some(primary_install_key.as_str());

    let sidebar = ScrollArea::new()
        .width(Size::px(DETAIL_SIDEBAR_W))
        .height(Size::fill())
        .spacing(12.)
        .child(
            rect()
                .vertical()
                .width(Size::fill())
                .corner_radius(rounded(12.))
                .overflow(Overflow::Clip)
                .background(colors::page_elevated())
                .border(border_all_color(1., colors::component_border()))
                .child(
                    rect()
                        .width(Size::fill())
                        .overflow(Overflow::Clip)
                        .child(PackageBanner::new(detail.icon_url.clone(), 110.)),
                )
                .child(
                    rect()
                        .vertical()
                        .width(Size::fill())
                        .padding(Gaps::new_all(12.))
                        .spacing(8.)
                        .child(
                            label()
                                .text(detail.name.clone())
                                .font_size(text_size(18.))
                                .font_weight(FontWeight::BOLD)
                                .max_lines(2)
                                .color(colors::fg_primary()),
                        )
                        .child({
                            let web = detail.website_url.clone();
                            rect()
                                .horizontal()
                                .cross_align(Alignment::Center)
                                .spacing(6.)
                                .padding(Gaps::new_symmetric(4., 8.))
                                .corner_radius(rounded(6.))
                                .background(colors::component_bg())
                                .cursor(CursorIcon::Pointer)
                                .on_press(move |_| {
                                    if let Some(ref u) = web {
                                        let _ = open::that(u);
                                    }
                                })
                                .child(Icon::new(provider).size(12.))
                                .child(
                                    label()
                                        .text(format!("{} on {provider}", section.type_singular()))
                                        .font_size(text_size(11.5))
                                        .color(colors::fg_secondary()),
                                )
                                .child(
                                    Icon::new(IconType::LinkExternal01)
                                        .size(11.)
                                        .color(colors::fg_secondary()),
                                )
                        })
                        .maybe(!detail.summary.is_empty(), |el| {
                            el.child(
                                label()
                                    .text(detail.summary.clone())
                                    .font_size(text_size(12.))
                                    .max_lines(4)
                                    .color(colors::fg_secondary()),
                            )
                        })
                        .child(
                            rect()
                                .horizontal()
                                .cross_align(Alignment::Center)
                                .spacing(4.)
                                .child(
                                    Icon::new(IconType::Download01)
                                        .size(12.)
                                        .color(colors::fg_secondary()),
                                )
                                .child(
                                    label()
                                        .text(format!("{} downloads", abbreviate_number(detail.downloads)))
                                        .font_size(text_size(11.))
                                        .color(colors::fg_secondary()),
                                ),
                        ),
                ),
        )
        .child(if installed_ver.is_some() {
            let pid_rm = detail.id.clone();
            rect()
                .horizontal()
                .width(Size::fill())
                .spacing(8.)
                .child(
                    rect()
                        .width(Size::flex(1.0))
                        .height(Size::px(36.))
                        .center()
                        .corner_radius(rounded(10.))
                        .background(colors::component_bg())
                        .child(installed_badge(InstallSource::Manual, 12.)),
                )
                .child(
                    Button::new()
                        .danger()
                        .small()
                        .height(Size::px(36.))
                        .on_press(move |_| {
                            match remove_bedrock_market_install(provider, &pid_rm) {
                                Ok(msg) => {
                                    installed_map.set(installed_bedrock_market_map());
                                    packs.set(list_bedrock_packs());
                                    worlds.set(list_bedrock_worlds());
                                    notice.set(Some(msg));
                                }
                                Err(err) => notice.set(Some(err)),
                            }
                        })
                        .child(Icon::new(IconType::Trash01).size(13.)),
                )
                .into_element()
        } else {
            let d_id = detail.id.clone();
            let d_slug = detail.slug.clone();
            let sec_slug = section.slug().to_string();
            let lf = latest_file.clone();
            let web_fb = detail.website_url.clone();
            Button::new()
                .primary()
                .width(Size::fill())
                .height(Size::px(38.))
                .enabled(!primary_busy && lf.is_some())
                .on_press(move |_| {
                    let Some(file) = lf.clone() else { return };
                    spawn_market_install(
                        primary_install_key.clone(),
                        provider,
                        d_id.clone(),
                        Some(file.version_id),
                        file.download_url,
                        Some(file.file_name),
                        d_slug.clone(),
                        sec_slug.clone(),
                        web_fb.clone(),
                        installing_key,
                        installed_map,
                        packs,
                        worlds,
                        notice,
                    );
                })
                .child(Icon::new(IconType::Download01).size(14.))
                .text(if primary_busy {
                    "Installing..."
                } else {
                    "Install to Bedrock"
                })
                .into_element()
        })
        .maybe(!detail.authors.is_empty(), |el| {
            el.child(
                rect()
                    .vertical()
                    .width(Size::fill())
                    .padding(Gaps::new_all(12.))
                    .corner_radius(rounded(12.))
                    .background(colors::page_elevated())
                    .border(border_all_color(1., colors::component_border()))
                    .spacing(8.)
                    .child(
                        label()
                            .text("Authors")
                            .font_size(text_size(14.))
                            .font_weight(FontWeight::BOLD)
                            .color(colors::fg_primary()),
                    )
                    .children(detail.authors.iter().take(6).map(|a| {
                        let url = a.url.clone();
                        rect()
                            .horizontal()
                            .width(Size::fill())
                            .cross_align(Alignment::Center)
                            .spacing(8.)
                            .cursor(if url.is_some() {
                                CursorIcon::Pointer
                            } else {
                                CursorIcon::Default
                            })
                            .on_press(move |_| {
                                if let Some(ref u) = url {
                                    let _ = open::that(u);
                                }
                            })
                            .child(Thumbnail::new(a.avatar_url.clone(), 28.).radius(14.))
                            .child(
                                label()
                                    .text(a.name.clone())
                                    .font_size(text_size(12.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .color(colors::fg_primary()),
                            )
                            .into_element()
                    })),
            )
        })
        .child(
            rect()
                .vertical()
                .width(Size::fill())
                .padding(Gaps::new_all(12.))
                .corner_radius(rounded(12.))
                .background(colors::page_elevated())
                .border(border_all_color(1., colors::component_border()))
                .spacing(8.)
                .child(
                    label()
                        .text("Details")
                        .font_size(text_size(14.))
                        .font_weight(FontWeight::BOLD)
                        .color(colors::fg_primary()),
                )
                .maybe(!detail.game_versions.is_empty(), |el| {
                    el.child(
                        label()
                            .text("Versions")
                            .font_size(text_size(11.5))
                            .color(colors::fg_secondary()),
                    )
                    .child(
                        rect()
                            .horizontal()
                            .width(Size::fill())
                            .spacing(4.)
                            .children(detail.game_versions.iter().take(6).map(|v| {
                                rect()
                                    .padding(Gaps::new_symmetric(2., 7.))
                                    .corner_radius(rounded(6.))
                                    .background(colors::component_bg())
                                    .border(border_all_color(1., colors::component_border()))
                                    .child(
                                        label()
                                            .text(v.clone())
                                            .font_size(text_size(10.5))
                                            .color(colors::fg_secondary()),
                                    )
                                    .into_element()
                            })),
                    )
                })
                .child(detail_meta_row("Edition", "Minecraft Bedrock"))
                .maybe(detail.license.as_ref().filter(|s| !s.is_empty()).is_some(), |el| {
                    el.child(detail_meta_row(
                        "License",
                        detail.license.as_deref().unwrap_or("—"),
                    ))
                })
                .maybe(!detail.created.is_empty(), |el| {
                    el.child(detail_meta_row("Created", &detail.created))
                })
                .maybe(!detail.updated.is_empty(), |el| {
                    el.child(detail_meta_row("Updated", &detail.updated))
                }),
        );

    let main_body: Element = match active_tab {
        1 => render_detail_versions(
            provider,
            &detail,
            section.slug(),
            detail_versions_page,
            installed_ver.as_deref(),
            installing_key,
            installed_map,
            packs,
            worlds,
            notice,
        ),
        2 if has_gallery => gallery_panel(detail.gallery.clone()).into_element(),
        _ => rect()
            .width(Size::fill())
            .padding(Gaps::new_all(20.))
            .corner_radius(rounded(12.))
            .background(colors::page_elevated())
            .border(border_all_color(1., colors::component_border()))
            .child(
                Markdown::new(detail.body_markdown.clone())
                    .width(Size::fill())
                    .style(MarkdownStyle {
                        color: colors::fg_primary(),
                        color_link: colors::code_info(),
                        color_code: colors::fg_primary(),
                        background_code: colors::component_bg(),
                        background_blockquote: colors::component_bg(),
                        border_blockquote: colors::brand(),
                        background_divider: colors::component_border(),
                        headings: [26., 22., 18., 16., 14., 13.],
                        paragraph_size: 13.,
                        code_font_size: 12.,
                        ..MarkdownStyle::default()
                    }),
            )
            .into_element(),
    };

    rect()
        .horizontal()
        .width(Size::fill())
        .height(Size::flex(1.0))
        .content(Content::Flex)
        .spacing(24.)
        .child(sidebar)
        .child(
            rect()
                .vertical()
                .content(Content::Flex)
                .width(Size::flex(1.0))
                .height(Size::fill())
                .spacing(12.)
                .child(tabs_bar)
                .child(
                    ScrollArea::new()
                        .width(Size::fill())
                        .height(Size::flex(1.0))
                        .padding(Gaps::new(0., SCROLLBAR_GUTTER, 0., 0.))
                        .child(main_body),
                ),
        )
        .into_element()
}

fn detail_meta_row(k: &str, v: &str) -> Element {
    rect()
        .horizontal()
        .width(Size::fill())
        .main_align(Alignment::SpaceBetween)
        .child(
            label()
                .text(k.to_string())
                .font_size(text_size(11.5))
                .color(colors::fg_secondary()),
        )
        .child(
            label()
                .text(v.to_string())
                .font_size(text_size(11.5))
                .color(colors::fg_primary()),
        )
        .into_element()
}

#[allow(clippy::too_many_arguments)]
fn render_detail_versions(
    provider: ProviderId,
    detail: &BedrockMarketDetail,
    section_slug: &str,
    versions_page: State<usize>,
    installed_ver_id: Option<&str>,
    installing_key: State<Option<String>>,
    installed_map: State<HashMap<(ProviderId, String), String>>,
    packs: State<Vec<BedrockPackItem>>,
    worlds: State<Vec<BedrockWorldItem>>,
    notice: State<Option<String>>,
) -> Element {
    if detail.versions.is_empty() {
        return rect()
            .width(Size::fill())
            .padding(Gaps::new_all(32.))
            .center()
            .child(
                label()
                    .text("No downloadable files published for this package yet.")
                    .font_size(text_size(13.))
                    .color(colors::fg_secondary()),
            )
            .into_element();
    }

    let current = *versions_page.read();
    let total = detail.versions.len();
    let total_pages = total.div_ceil(VERSIONS_PAGE_SIZE).max(1);
    let current = current.min(total_pages - 1);
    let start = current * VERSIONS_PAGE_SIZE;
    let slice: Vec<BedrockVersionFile> = detail
        .versions
        .iter()
        .skip(start)
        .take(VERSIONS_PAGE_SIZE)
        .cloned()
        .collect();

    rect()
        .vertical()
        .width(Size::fill())
        .spacing(10.)
        .children(slice.into_iter().map(|v| {
            let is_ver_installed = installed_ver_id == Some(v.version_id.as_str());
            let install_key = format!("{provider:?}:{}:{}", detail.id, v.version_id);
            let busy = installing_key.read().as_deref() == Some(install_key.as_str());
            let pid = detail.id.clone();
            let slug = detail.slug.clone();
            let sec = section_slug.to_string();
            let web_fb = detail.website_url.clone();
            let vf = v.clone();

            let rt_char = v.release_type.chars().next().unwrap_or('R').to_ascii_uppercase();
            let mut stats = vec![format!("{} downloads", abbreviate_number(v.downloads))];
            if v.file_size > 0 {
                stats.push(format_size(v.file_size));
            }
            if !v.published.is_empty() {
                stats.push(v.published.clone());
            }

            rect()
                .horizontal()
                .width(Size::fill())
                .padding(Gaps::new_symmetric(12., 14.))
                .spacing(12.)
                .cross_align(Alignment::Center)
                .corner_radius(rounded(10.))
                .background(colors::page_elevated())
                .border(border_all_color(1., colors::component_border()))
                .child(
                    rect()
                        .width(Size::px(28.))
                        .height(Size::px(28.))
                        .corner_radius(rounded(7.))
                        .background(colors::component_bg())
                        .center()
                        .child(
                            label()
                                .text(rt_char.to_string())
                                .font_size(text_size(12.))
                                .font_weight(FontWeight::BOLD)
                                .color(colors::brand()),
                        ),
                )
                .child(
                    rect()
                        .vertical()
                        .width(Size::flex(1.0))
                        .spacing(4.)
                        .child(
                            label()
                                .text(v.display_name)
                                .font_size(text_size(13.5))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .color(colors::fg_primary()),
                        )
                        .child(
                            rect()
                                .horizontal()
                                .spacing(6.)
                                .children(v.game_versions.into_iter().take(4).map(|gv| {
                                    rect()
                                        .padding(Gaps::new_symmetric(2., 6.))
                                        .corner_radius(rounded(5.))
                                        .background(colors::component_bg())
                                        .child(
                                            label()
                                                .text(gv)
                                                .font_size(text_size(10.5))
                                                .color(colors::fg_secondary()),
                                        )
                                        .into_element()
                                })),
                        )
                        .child(
                            label()
                                .text(stats.join("  ·  "))
                                .font_size(text_size(11.))
                                .color(colors::fg_secondary()),
                        ),
                )
                .child(if is_ver_installed {
                    installed_badge(InstallSource::Manual, 11.5).into_element()
                } else {
                    Button::new()
                        .secondary()
                        .small()
                        .enabled(!busy)
                        .on_press(move |_| {
                            spawn_market_install(
                                install_key.clone(),
                                provider,
                                pid.clone(),
                                Some(vf.version_id.clone()),
                                vf.download_url.clone(),
                                Some(vf.file_name.clone()),
                                slug.clone(),
                                sec.clone(),
                                web_fb.clone(),
                                installing_key,
                                installed_map,
                                packs,
                                worlds,
                                notice,
                            );
                        })
                        .text(if busy { "Installing..." } else { "Install" })
                        .into_element()
                })
                .into_element()
        }))
        .maybe(total_pages > 1, |el| {
            el.child(Pagination::new(versions_page, total_pages))
        })
        .into_element()
}

fn category_row_btn(
    label_text: String,
    active: bool,
    mut on_click: impl FnMut() + 'static,
) -> Element {
    rect()
        .horizontal()
        .width(Size::fill())
        .height(Size::px(29.))
        .cross_align(Alignment::Center)
        .padding(Gaps::new_symmetric(0., 10.))
        .corner_radius(rounded(8.))
        .maybe(active, |el| {
            el.background(colors::brand().with_a(40))
                .border(border_all_color(1., colors::brand().with_a(115)))
        })
        .cursor(CursorIcon::Pointer)
        .on_press(move |_| on_click())
        .child(
            label()
                .text(label_text)
                .font_size(text_size(12.))
                .max_lines(1)
                .text_overflow(TextOverflow::Ellipsis)
                .font_weight(if active {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .color(if active {
                    colors::fg_primary()
                } else {
                    colors::fg_secondary()
                }),
        )
        .into_element()
}

#[derive(PartialEq)]
struct BedrockPickerModal {
    instances: Vec<BedrockInstance>,
    active_id: String,
    on_close: EventHandler<()>,
    on_pick: EventHandler<String>,
}

impl Component for BedrockPickerModal {
    fn render(&self) -> impl IntoElement {
        let query = use_state(String::new);
        let mut active_tab = use_state(|| 0usize);
        let on_close = self.on_close.clone();
        let on_close2 = self.on_close.clone();
        let outside = self.on_close.clone();
        let on_pick = self.on_pick.clone();
        let needle = query.read().trim().to_ascii_lowercase();

        let filtered: Vec<BedrockInstance> = self
            .instances
            .iter()
            .filter(|i| {
                needle.is_empty()
                    || i.name.to_ascii_lowercase().contains(&needle)
                    || i.version.to_ascii_lowercase().contains(&needle)
            })
            .cloned()
            .collect();

        let tabs = [
            TabItem::new(t("oneclient.bedrock.picker.all"), *active_tab.read() == 0)
                .on_press(move |_| active_tab.set(0)),
            TabItem::new(t("oneclient.bedrock.picker.gala"), *active_tab.read() == 1)
                .on_press(move |_| active_tab.set(1)),
        ];

        let cards: Vec<Element> = filtered
            .into_iter()
            .map(|inst| {
                let selected = inst.id == self.active_id;
                let id_pick = inst.id.clone();
                let on_pick = on_pick.clone();
                let (art_key, art_bytes) = bundled_asset_preview(&inst.art_asset, ART_PREVIEW_EDGE);
                rect()
                    .key(inst.id.clone())
                    .width(Size::fill())
                    .height(Size::fill())
                    .corner_radius(rounded(16.))
                    .overflow(Overflow::Clip)
                    .background(colors::page_elevated())
                    .cursor(CursorIcon::Pointer)
                    .on_press(move |_| on_pick.call(id_pick.clone()))
                    .child(
                        ImageViewer::new((art_key, art_bytes))
                            .width(Size::fill())
                            .height(Size::fill())
                            .position(Position::new_absolute())
                            .aspect_ratio(freya::elements::image::AspectRatio::Max)
                            .image_cover(freya::elements::image::ImageCover::Center),
                    )
                    .child(
                        rect()
                            .width(Size::fill())
                            .height(Size::fill())
                            .padding(12.)
                            .spacing(4.)
                            .main_align(Alignment::End)
                            .corner_radius(rounded(16.))
                            .border(
                                border_all_color(
                                    if selected { 2. } else { 1. },
                                    if selected {
                                        colors::brand()
                                    } else {
                                        colors::component_border()
                                    },
                                )
                                .alignment(BorderAlignment::Inner),
                            )
                            .layer(Layer::Relative(3))
                            .background(
                                LinearGradient::new()
                                    .angle(0.)
                                    .stop((Color::from_af32rgb(0.1, 11, 16, 19), 0.))
                                    .stop((Color::from_af32rgb(0.6, 11, 16, 19), 55.))
                                    .stop((Color::from_af32rgb(0.95, 11, 16, 19), 100.)),
                            )
                            .child(
                                label()
                                    .text(inst.name)
                                    .font_size(text_size(20.))
                                    .font_weight(FontWeight::SEMI_BOLD)
                                    .max_lines(1)
                                    .color(Color::WHITE),
                            )
                            .child(
                                label()
                                    .text(format!("{} · Gala Client", inst.version))
                                    .font_size(text_size(11.))
                                    .max_lines(1)
                                    .text_overflow(TextOverflow::Ellipsis)
                                    .color(colors::on_media().with_a(150)),
                            ),
                    )
                    .into_element()
            })
            .collect();

        OverlayPopup::new()
            .overlay_level(OVERLAY_BASE_LEVEL + 2)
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
                        rect()
                            .vertical()
                            .width(Size::px(820.))
                            .height(Size::Inner)
                            .max_width(Size::window_percent(95.))
                            .max_height(Size::window_percent(85.))
                            .padding(Gaps::new(8., 22., 22., 22.))
                            .spacing(14.)
                            .corner_radius(rounded(16.))
                            .background(colors::page())
                            .border(border_all_color(1., colors::component_border()))
                            .on_press(|e: Event<PressEventData>| e.stop_propagation())
                            .child(
                                rect()
                                    .horizontal()
                                    .width(Size::fill())
                                    .content(Content::Flex)
                                    .cross_align(Alignment::Center)
                                    .spacing(12.)
                                    .child(
                                        TabBar::new()
                                            .width(Size::auto())
                                            .height(Size::px(36.))
                                            .spacing(18.)
                                            .font_size(text_size(14.))
                                            .tabs(tabs),
                                    )
                                    .child(rect().width(Size::flex(1.0)))
                                    .child(
                                        TextInput::new(query)
                                            .search()
                                            .clearable()
                                            .width(Size::px(220.))
                                            .placeholder(t("oneclient.bedrock.picker.search"))
                                            .leading(
                                                Icon::new(IconType::SearchMd)
                                                    .size(14.)
                                                    .color(colors::fg_secondary())
                                                    .into_element(),
                                            ),
                                    )
                                    .child(
                                        Button::new()
                                            .ghost()
                                            .icon()
                                            .on_press(move |_| on_close2.call(()))
                                            .child(Icon::new(IconType::XClose)),
                                    ),
                            )
                            .child(
                                ScrollArea::new()
                                    .width(Size::fill())
                                    .height(Size::window_percent(58.))
                                    .scrollbar_gutter(true)
                                    .child(fixed_grid(cards, 3, 150., 12.)),
                            ),
                    ),
            )
    }
}

#[derive(PartialEq)]
struct BedrockOverrideModal {
    versions: Vec<String>,
    current: Option<String>,
    on_close: EventHandler<()>,
    on_apply: EventHandler<Option<String>>,
}

impl Component for BedrockOverrideModal {
    fn render(&self) -> impl IntoElement {
        let intro = use_popup_intro();
        let initial = self.current.clone();
        let mut draft = use_state(move || initial);
        let on_close = self.on_close.clone();
        let outside = self.on_close.clone();
        let on_apply = self.on_apply.clone();
        let on_reset = self.on_apply.clone();

        let rows = std::iter::once((None, t("oneclient.bedrock.any_version").to_string()))
            .chain(self.versions.iter().cloned().map(|v| (Some(v.clone()), v)))
            .map(move |(val, label_txt)| {
                let selected = *draft.read() == val;
                let val_set = val.clone();
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .height(Size::px(30.))
                    .cross_align(Alignment::Center)
                    .padding(Gaps::new_symmetric(0., 10.))
                    .corner_radius(rounded(8.))
                    .maybe(selected, |el| {
                        el.background(colors::brand().with_a(40))
                            .border(border_all_color(1., colors::brand().with_a(115)))
                    })
                    .cursor(CursorIcon::Pointer)
                    .on_press(move |_| draft.set(val_set.clone()))
                    .child(
                        label()
                            .text(label_txt)
                            .font_size(text_size(12.5))
                            .color(if selected {
                                colors::fg_primary()
                            } else {
                                colors::fg_secondary()
                            }),
                    )
                    .into_element()
            })
            .collect::<Vec<_>>();

        OverlayPopup::new()
            .overlay_level(OVERLAY_BASE_LEVEL)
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
                            .padding(Gaps::new_all(22.))
                            .spacing(12.)
                            .on_press(|e: Event<PressEventData>| e.stop_propagation())
                            .child(
                                label()
                                    .text(t("oneclient.bedrock.override_title"))
                                    .font_size(text_size(17.))
                                    .font_weight(FontWeight::BOLD)
                                    .color(colors::fg_primary()),
                            )
                            .child(
                                label()
                                    .text("Search and install Bedrock content for another version.")
                                    .font_size(text_size(12.5))
                                    .color(colors::fg_secondary()),
                            )
                            .child(
                                label()
                                    .text("BEDROCK VERSION")
                                    .font_size(text_size(10.5))
                                    .letter_spacing(1.2)
                                    .color(colors::fg_secondary()),
                            )
                            .child(
                                ScrollArea::new()
                                    .width(Size::fill())
                                    .height(Size::px(240.))
                                    .spacing(2.)
                                    .children(rows),
                            )
                            .child(
                                rect()
                                    .horizontal()
                                    .width(Size::fill())
                                    .main_align(Alignment::End)
                                    .spacing(8.)
                                    .child(
                                        Button::new()
                                            .secondary()
                                            .text("Reset")
                                            .on_press(move |_| on_reset.call(None)),
                                    )
                                    .child(
                                        Button::new()
                                            .primary()
                                            .text("Apply")
                                            .on_press(move |_| on_apply.call(draft.read().clone())),
                                    ),
                            ),
                    ),
            )
    }
}

fn installed_content_view(
    mut packs: State<Vec<BedrockPackItem>>,
    mut worlds: State<Vec<BedrockWorldItem>>,
    mut notice: State<Option<String>>,
) -> Element {
    let pack_list = packs.read().clone();
    let world_list = worlds.read().clone();

    ScrollArea::new()
        .width(Size::fill())
        .height(Size::flex(1.0))
        .scrollbar_gutter(true)
        .spacing(10.)
        .child(
            rect()
                .horizontal()
                .width(Size::fill())
                .main_align(Alignment::SpaceBetween)
                .cross_align(Alignment::Center)
                .child(
                    label()
                        .text(format!(
                            "Installed Packs ({}) & Worlds ({})",
                            pack_list.len(),
                            world_list.len()
                        ))
                        .font_size(text_size(15.))
                        .font_weight(FontWeight::SEMI_BOLD)
                        .color(colors::fg_primary()),
                )
                .child(
                    rect()
                        .horizontal()
                        .spacing(8.)
                        .child(
                            Button::new()
                                .secondary()
                                .on_press(move |_| {
                                    spawn(async move {
                                        if let Some(file) = rfd::AsyncFileDialog::new()
                                            .set_title("Import .mcpack / .mcaddon / .mcworld")
                                            .add_filter(
                                                "Bedrock Packages",
                                                &["mcpack", "mcaddon", "mcworld", "zip"],
                                            )
                                            .pick_file()
                                            .await
                                        {
                                            let path = file.path().to_path_buf();
                                            if let Ok(Ok(msg)) = tokio::spawn(async move {
                                                import_bedrock_package(&path).await
                                            })
                                            .await
                                            {
                                                packs.set(list_bedrock_packs());
                                                worlds.set(list_bedrock_worlds());
                                                notice.set(Some(msg));
                                            }
                                        }
                                    });
                                })
                                .child(Icon::new(IconType::Plus).size(14.))
                                .text("Import Package"),
                        )
                        .child(
                            Button::new()
                                .secondary()
                                .on_press(move |_| {
                                    if let Some(dir) = resolve_bedrock_folder(Some("com.mojang")) {
                                        let _ = open::that(dir);
                                    }
                                })
                                .child(Icon::new(IconType::Folder).size(14.))
                                .text("com.mojang"),
                        )
                        .child(
                            Button::new()
                                .secondary()
                                .on_press(move |_| {
                                    packs.set(list_bedrock_packs());
                                    worlds.set(list_bedrock_worlds());
                                })
                                .text("Refresh"),
                        ),
                ),
        )
        .children(pack_list.into_iter().map(|p| {
            let op = p.path.clone();
            let dp = p.path.clone();
            rect()
                .horizontal()
                .width(Size::fill())
                .padding(Gaps::new_symmetric(10., 14.))
                .corner_radius(rounded(10.))
                .background(colors::page_elevated())
                .border(border_all_color(1., colors::component_border()))
                .cross_align(Alignment::Center)
                .spacing(10.)
                .child(
                    rect()
                        .vertical()
                        .width(Size::flex(1.0))
                        .child(
                            label()
                                .text(p.name)
                                .font_size(text_size(14.))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .color(colors::fg_primary()),
                        )
                        .child(
                            label()
                                .text(format!(
                                    "{} · {} · {}",
                                    p.pack_type,
                                    p.folder,
                                    format_size(p.size_bytes)
                                ))
                                .font_size(text_size(12.))
                                .color(colors::fg_secondary()),
                        ),
                )
                .child(
                    Button::new()
                        .secondary()
                        .on_press(move |_| {
                            let _ = open::that(&op);
                        })
                        .text("Open"),
                )
                .child(
                    Button::new()
                        .ghost()
                        .icon()
                        .on_press(move |_| {
                            let _ = std::fs::remove_dir_all(&dp);
                            packs.set(list_bedrock_packs());
                            notice.set(Some("Deleted pack.".into()));
                        })
                        .child(Icon::new(IconType::Trash01).size(14.)),
                )
                .into_element()
        }))
        .children(world_list.into_iter().map(|w| {
            let op = w.path.clone();
            let dp = w.path.clone();
            rect()
                .horizontal()
                .width(Size::fill())
                .padding(Gaps::new_symmetric(10., 14.))
                .corner_radius(rounded(10.))
                .background(colors::page_elevated())
                .border(border_all_color(1., colors::component_border()))
                .cross_align(Alignment::Center)
                .spacing(10.)
                .child(
                    rect()
                        .vertical()
                        .width(Size::flex(1.0))
                        .child(
                            label()
                                .text(w.name)
                                .font_size(text_size(14.))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .color(colors::fg_primary()),
                        )
                        .child(
                            label()
                                .text(format!(
                                    "Bedrock World · {} · {}",
                                    w.folder,
                                    format_size(w.size_bytes)
                                ))
                                .font_size(text_size(12.))
                                .color(colors::fg_secondary()),
                        ),
                )
                .child(
                    Button::new()
                        .secondary()
                        .on_press(move |_| {
                            let _ = open::that(&op);
                        })
                        .text("Open"),
                )
                .child(
                    Button::new()
                        .ghost()
                        .icon()
                        .on_press(move |_| {
                            let _ = std::fs::remove_dir_all(&dp);
                            worlds.set(list_bedrock_worlds());
                            notice.set(Some("Deleted world.".into()));
                        })
                        .child(Icon::new(IconType::Trash01).size(14.)),
                )
                .into_element()
        }))
        .into_element()
}

#[derive(PartialEq)]
pub struct BedrockPackage {
    pub section: String,
    pub provider: u8,
    pub project_id: String,
}

impl Component for BedrockPackage {
    fn render(&self) -> impl IntoElement {
        let provider = match self.provider {
            1 => ProviderId::CurseForge,
            _ => ProviderId::Modrinth,
        };
        let cur_section = BrowseSection::from_slug(&self.section);
        let project_id = self.project_id.clone();

        let mut detail_state = use_state(|| Option::<Result<BedrockMarketDetail, String>>::None);
        let mut detail_loading = use_state(|| true);
        let detail_tab = use_state(|| 0usize);
        let detail_versions_page = use_state(|| 0usize);
        let installing_key = use_state(|| Option::<String>::None);
        let installed_map = use_state(installed_bedrock_market_map);
        let packs = use_state(list_bedrock_packs);
        let worlds = use_state(list_bedrock_worlds);
        let mut notice = use_state(|| Option::<String>::None);

        let fetch_key = (provider as u8, project_id.clone());
        use_side_effect_with_deps(&fetch_key, move |(_, id)| {
            let id = id.clone();
            detail_loading.set(true);
            detail_state.set(None);
            spawn(async move {
                let res = tokio::spawn(async move { get_bedrock_market_detail(provider, &id).await })
                    .await
                    .map_err(|e| e.to_string())
                    .and_then(|r| r);
                detail_state.set(Some(res));
                detail_loading.set(false);
            });
        });

        let inst_map = installed_map.read().clone();

        rect()
            .vertical()
            .width(Size::fill())
            .height(Size::fill())
            .overflow(Overflow::Clip)
            .padding(Gaps::new(0., 40., 28., 40.))
            .spacing(12.)
            .maybe_child(notice.read().clone().map(|msg| {
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .padding(Gaps::new_symmetric(8., 12.))
                    .corner_radius(rounded(8.))
                    .background(colors::page_elevated())
                    .border(border_all_color(1., colors::brand()))
                    .main_align(Alignment::SpaceBetween)
                    .cross_align(Alignment::Center)
                    .child(
                        label()
                            .text(msg)
                            .font_size(text_size(12.5))
                            .color(colors::fg_primary()),
                    )
                    .child(
                        Button::new()
                            .ghost()
                            .small()
                            .on_press(move |_| notice.set(None))
                            .text("Dismiss"),
                    )
            }))
            .child(render_project_detail(
                provider,
                &project_id,
                cur_section,
                detail_state.read().clone(),
                *detail_loading.read(),
                detail_tab,
                detail_versions_page,
                installing_key,
                &inst_map,
                installed_map,
                packs,
                worlds,
                notice,
            ))
            .into_element()
    }
}
