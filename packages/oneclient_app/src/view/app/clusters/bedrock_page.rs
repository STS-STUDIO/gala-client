use std::path::PathBuf;

use freya::prelude::*;
use freya::router::RouterContext;
use oneclient_cluster::naming::{MAX_NAME_CHARS, validate_instance_name};
use oneclient_core::game::bedrock::{
    BedrockInstance, BedrockVersionEntry, art_asset_for_version, default_description_for_version,
    detect_wine_runtime, list_available_versions, list_bedrock_packs, list_bedrock_worlds,
    resolve_bedrock_folder,
};
use oneclient_core::settings::ViewLayout;

use super::instance::{
    DetailsState, Rail, RowState, Shell, WideCard, details_body, rail, shell, steps_card,
    wide_card,
};
use crate::components::{
    ART_PREVIEW_EDGE, BedrockContextMenu, BedrockMenuTarget, Button, DynamicArt, FilterMenu,
    FilterOption, Icon, IconType, ScrollArea, Segment, SegmentedControl, TabBar, TabItem,
    TextInput, open_menu_at,
};
use crate::hooks::{use_bedrock_hub, use_dispatch, use_version_art_gallery};
use crate::i18n::t;
use crate::routes::Route;
use crate::theme::{colors, rounded, text_size};
use crate::ui::{border_all_color, fixed_grid, grid_columns_for_width, window_logical_size};

const PAGE_PADDING: Gaps = Gaps::new(12., 28., 28., 28.);
const COLUMN_GAP_PX: f32 = 24.;
const CARD_GAP_PX: f32 = 10.;
const ROW_GAP_PX: f32 = 8.;
const CARD_HEIGHT_PX: f32 = 150.;
const ROW_HEIGHT_PX: f32 = 56.;
const MAX_CARD_WIDTH_PX: f32 = 300.;
const MAX_ROW_WIDTH_PX: f32 = 480.;
const SIDEBAR_WIDTH_PX: f32 = 360.;
const COMPACT_SIDEBAR_WIDTH_PX: f32 = 280.;
const COMPACT_BELOW_PX: f32 = 1000.;
const INLINE_SEARCH_MIN_PX: f32 = 640.;
const SEARCH_WIDTH_PX: f32 = 220.;
const TOOLBAR_HEIGHT_PX: f32 = 44.;

#[derive(Clone, Copy, PartialEq)]
enum BedrockTab {
    All,
    GalaClient,
}

impl BedrockTab {
    const ALL: [BedrockTab; 2] = [BedrockTab::All, BedrockTab::GalaClient];
    fn label(self) -> &'static str {
        match self {
            BedrockTab::All => t("oneclient.bedrock.picker.all"),
            BedrockTab::GalaClient => t("oneclient.bedrock.picker.gala"),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum BedrockSort {
    RecentFirst,
    OldestFirst,
    NameAsc,
    NameDesc,
}

impl BedrockSort {
    const ALL: [BedrockSort; 4] = [
        BedrockSort::RecentFirst,
        BedrockSort::OldestFirst,
        BedrockSort::NameAsc,
        BedrockSort::NameDesc,
    ];
    fn label(self) -> &'static str {
        match self {
            BedrockSort::RecentFirst => "Recently played",
            BedrockSort::OldestFirst => "Least recently played",
            BedrockSort::NameAsc => "Name (A-Z)",
            BedrockSort::NameDesc => "Name (Z-A)",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum StatusFilter {
    All,
    InstalledOnly,
    DownloadableOnly,
}

impl StatusFilter {
    const ALL: [StatusFilter; 3] = [
        StatusFilter::All,
        StatusFilter::InstalledOnly,
        StatusFilter::DownloadableOnly,
    ];
    fn label(self) -> &'static str {
        match self {
            StatusFilter::All => "All Versions",
            StatusFilter::InstalledOnly => "Installed Only",
            StatusFilter::DownloadableOnly => "Installable Only",
        }
    }
}

#[derive(PartialEq)]
pub struct BedrockClusters;

impl Component for BedrockClusters {
    fn render(&self) -> impl IntoElement {
        let hub = use_bedrock_hub();
        let dispatch = use_dispatch();
        let mut active_tab = use_state(|| BedrockTab::All);
        let query = use_state(String::new);
        let mut sort = use_state(|| BedrockSort::RecentFirst);
        let mut status_filter = use_state(|| StatusFilter::All);
        let layout = use_state(|| ViewLayout::Grid);
        let mut body_width =
            use_state(|| window_logical_size().width - PAGE_PADDING.left() - PAGE_PADDING.right());
        let mut show_create = use_state(|| false);
        let mut remote_versions = use_state(Vec::<BedrockVersionEntry>::new);

        use_hook(move || {
            spawn(async move {
                if let Ok(res) = tokio::spawn(async { list_available_versions().await })
                    .await
                    .ok()
                    .unwrap_or(Err(String::new()))
                {
                    remote_versions.set(res);
                }
            });
        });

        let body_w = *body_width.read();
        let sidebar_w = if body_w < COMPACT_BELOW_PX {
            COMPACT_SIDEBAR_WIDTH_PX
        } else {
            SIDEBAR_WIDTH_PX
        };
        let main_w = body_w - sidebar_w - COLUMN_GAP_PX;
        let inline_search = main_w >= INLINE_SEARCH_MIN_PX;
        let is_grid = *layout.read() == ViewLayout::Grid;
        let (columns, item_height, gap) = if is_grid {
            (
                grid_columns_for_width(main_w, MAX_CARD_WIDTH_PX, CARD_GAP_PX),
                CARD_HEIGHT_PX,
                CARD_GAP_PX,
            )
        } else {
            (
                grid_columns_for_width(main_w, MAX_ROW_WIDTH_PX, ROW_GAP_PX),
                ROW_HEIGHT_PX,
                ROW_GAP_PX,
            )
        };

        let needle = query.read().trim().to_ascii_lowercase();
        let sf = *status_filter.read();
        let mut shown_instances: Vec<BedrockInstance> = hub
            .instances
            .iter()
            .filter(|inst| {
                let status_ok = match sf {
                    StatusFilter::All => true,
                    StatusFilter::InstalledOnly => inst.installed,
                    StatusFilter::DownloadableOnly => !inst.installed,
                };
                let query_ok = needle.is_empty()
                    || inst.name.to_ascii_lowercase().contains(&needle)
                    || inst.version.to_ascii_lowercase().contains(&needle)
                    || inst.subtitle.to_ascii_lowercase().contains(&needle);
                status_ok && query_ok
            })
            .cloned()
            .collect();

        match *sort.read() {
            BedrockSort::RecentFirst => {
                shown_instances.sort_by(|a, b| b.last_played.cmp(&a.last_played));
            }
            BedrockSort::OldestFirst => {
                shown_instances.sort_by(|a, b| a.last_played.cmp(&b.last_played));
            }
            BedrockSort::NameAsc => {
                shown_instances.sort_by_key(|c| c.name.to_ascii_lowercase());
            }
            BedrockSort::NameDesc => {
                shown_instances.sort_by_key(|c| std::cmp::Reverse(c.name.to_ascii_lowercase()));
            }
        }

        let active_inst = hub
            .instances
            .iter()
            .find(|i| i.id == hub.active_id)
            .or_else(|| shown_instances.first())
            .or_else(|| hub.instances.first())
            .cloned();

        let sort_by = *sort.read();
        let filter_active = sort_by != BedrockSort::RecentFirst || sf != StatusFilter::All;
        let make_filter_controls = move || {
            let filter_menu = FilterMenu::new(filter_active)
                .section(
                    "Sort by",
                    BedrockSort::ALL.map(|opt| {
                        FilterOption::new(opt.label(), sort_by == opt, move |()| sort.set(opt))
                    }),
                )
                .section(
                    "Status",
                    StatusFilter::ALL.map(|opt| {
                        FilterOption::new(opt.label(), sf == opt, move |()| status_filter.set(opt))
                    }),
                );

            let layout_toggle = SegmentedControl::new(layout)
                .height(34.)
                .icon_size(15.)
                .equal_width(34.)
                .segment(Segment::new(ViewLayout::List).icon(IconType::ParagraphWrap))
                .segment(Segment::new(ViewLayout::Grid).icon(IconType::DotsGrid));

            (filter_menu, layout_toggle)
        };

        let tabs = BedrockTab::ALL.map(|tab| {
            TabItem::new(tab.label(), *active_tab.read() == tab).on_press(move |_| active_tab.set(tab))
        });

        let cards: Vec<Element> = shown_instances
            .iter()
            .map(|inst| {
                let selected = active_inst.as_ref().is_some_and(|a| a.id == inst.id);
                BedrockVersionTile {
                    inst: inst.clone(),
                    selected,
                    is_grid,
                    key: DiffKey::None,
                }
                .into_element()
            })
            .collect();

        let wine = detect_wine_runtime();
        let packs_len = list_bedrock_packs().len();
        let worlds_len = list_bedrock_worlds().len();

        rect()
            .vertical()
            .width(Size::fill())
            .height(Size::fill())
            .overflow(Overflow::Clip)
            .padding(PAGE_PADDING)
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .height(Size::fill())
                    .content(Content::Flex)
                    .spacing(COLUMN_GAP_PX)
                    .on_sized(move |event: Event<SizedEventData>| {
                        let w = event.data().area.width();
                        if (w - *body_width.peek()).abs() > 0.5 {
                            *body_width.write() = w;
                        }
                    })
                    .child(
                        rect()
                            .vertical()
                            .width(Size::flex(1.0))
                            .height(Size::fill())
                            .content(Content::Flex)
                            .spacing(18.)
                            .child(
                                rect()
                                    .horizontal()
                                    .width(Size::fill())
                                    .cross_align(Alignment::End)
                                    .content(Content::Flex)
                                    .spacing(16.)
                                    .child(
                                        rect()
                                            .vertical()
                                            .width(Size::flex(1.))
                                            .spacing(6.)
                                            .child(
                                                label()
                                                    .text("Versions")
                                                    .font_size(text_size(32.))
                                                    .font_weight(FontWeight::SEMI_BOLD)
                                                    .color(colors::fg_strong()),
                                            )
                                            .child(
                                                label()
                                                    .text("Pick a Gala Client Bedrock version, or create a new Bedrock instance.")
                                                    .font_size(text_size(13.))
                                                    .color(colors::fg_secondary()),
                                            ),
                                    )
                                    .child(
                                        Button::new()
                                            .primary()
                                            .on_press(move |_| show_create.set(true))
                                            .child(Icon::new(IconType::Plus).size(16.))
                                            .text("New instance"),
                                    ),
                            )
                            .child({
                                let (filter_menu, layout_toggle) = make_filter_controls();
                                let right_tools = rect()
                                    .horizontal()
                                    .spacing(8.)
                                    .child(
                                        TextInput::new(query)
                                            .search()
                                            .clearable()
                                            .width(Size::px(SEARCH_WIDTH_PX))
                                            .height(Size::px(34.))
                                            .placeholder("Search instances")
                                            .leading(
                                                Icon::new(IconType::SearchMd)
                                                    .size(14.)
                                                    .color(colors::fg_secondary())
                                                    .into_element(),
                                            ),
                                    )
                                    .child(filter_menu)
                                    .child(layout_toggle);
                                rect()
                                    .horizontal()
                                    .width(Size::fill())
                                    .height(Size::px(TOOLBAR_HEIGHT_PX))
                                    .cross_align(Alignment::Center)
                                    .content(Content::Flex)
                                    .border(bottom_border())
                                    .child(
                                        TabBar::new()
                                            .width(Size::auto())
                                            .height(Size::fill())
                                            .spacing(24.)
                                            .font_size(text_size(14.))
                                            .tabs(tabs),
                                    )
                                    .child(rect().width(Size::flex(1.0)))
                                    .maybe_child(inline_search.then_some(right_tools))
                            })
                            .maybe_child((!inline_search).then(|| {
                                let (filter_menu, layout_toggle) = make_filter_controls();
                                rect()
                                    .horizontal()
                                    .width(Size::fill())
                                    .content(Content::Flex)
                                    .spacing(8.)
                                    .child(
                                        TextInput::new(query)
                                            .search()
                                            .clearable()
                                            .width(Size::flex(1.0))
                                            .height(Size::px(34.))
                                            .placeholder("Search instances")
                                            .leading(
                                                Icon::new(IconType::SearchMd)
                                                    .size(14.)
                                                    .color(colors::fg_secondary())
                                                    .into_element(),
                                            ),
                                    )
                                    .child(filter_menu)
                                    .child(layout_toggle)
                                    .into_element()
                            }))
                            .child(
                                ScrollArea::new()
                                    .width(Size::fill())
                                    .height(Size::flex(1.0))
                                    .scrollbar_gutter(true)
                                    .spacing(22.)
                                    .child(
                                        rect()
                                            .vertical()
                                            .width(Size::fill())
                                            .spacing(10.)
                                            .child(
                                                rect()
                                                    .horizontal()
                                                    .cross_align(Alignment::Center)
                                                    .spacing(10.)
                                                    .child(
                                                        label()
                                                            .text("Gala Client")
                                                            .font_size(text_size(14.))
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .color(colors::fg_primary()),
                                                    )
                                                    .child(
                                                        label()
                                                            .text("Bedrock Edition · Exclusive Gala Client Injection")
                                                            .font_size(text_size(12.))
                                                            .color(colors::fg_secondary()),
                                                    ),
                                            )
                                            .child(if cards.is_empty() {
                                                label()
                                                    .text("No Bedrock versions match your search or filter.")
                                                    .font_size(text_size(13.))
                                                    .color(colors::fg_secondary())
                                                    .into_element()
                                            } else {
                                                fixed_grid(cards, columns, item_height, gap)
                                            }),
                                    ),
                            ),
                    )
                    .child(render_bedrock_sidebar(
                        active_inst,
                        sidebar_w,
                        hub.status.clone(),
                        wine.name,
                        packs_len,
                        worlds_len,
                        dispatch.clone(),
                    )),
            )
            .maybe_child(show_create.read().then(|| {
                CreateBedrockModal {
                    show: show_create,
                    catalog: remote_versions.read().clone(),
                    dispatch: dispatch.clone(),
                }
                .into_element()
            }))
            .into_element()
    }
}

#[derive(PartialEq)]
struct BedrockVersionTile {
    inst: BedrockInstance,
    selected: bool,
    is_grid: bool,
    key: DiffKey,
}

impl Component for BedrockVersionTile {
    fn render(&self) -> impl IntoElement {
        let dispatch = use_dispatch();
        let mut hovering = use_state(|| false);
        let menu_at = use_state(|| None::<(f32, f32)>);
        let gallery = use_version_art_gallery();

        let inst = &self.inst;
        let selected = self.selected;
        let hovered = *hovering.read();
        let id_pick = inst.id.clone();
        let cover = inst
            .cover_path
            .as_deref()
            .map(PathBuf::from)
            .filter(|p| p.is_file());
        let tile_art = DynamicArt::for_bedrock_version(
            &inst.version,
            &inst.art_asset,
            cover,
            false,
            &gallery,
        )
        .preview_edge(ART_PREVIEW_EDGE);
        let menu_target = BedrockMenuTarget {
            instance_id: inst.id.clone(),
            version: inst.version.clone(),
            title: inst.name.clone(),
        };

        let status_word = if inst.installed {
            t("oneclient.bedrock.status.installed")
        } else {
            t("oneclient.bedrock.status.ready")
        };

        if self.is_grid {
            let border = if selected {
                border_all_color(2., colors::brand())
            } else if hovered {
                border_all_color(1., colors::component_border_hover())
            } else {
                border_all_color(1., colors::component_border())
            };
            let art_opacity = if selected {
                1.0
            } else if hovered {
                0.85
            } else {
                0.6
            };

            rect()
                .key(inst.id.clone())
                .width(Size::fill())
                .height(Size::px(CARD_HEIGHT_PX))
                .corner_radius(rounded(16.))
                .overflow(Overflow::Clip)
                .background(colors::page_elevated())
                .cursor(CursorIcon::Pointer)
                .on_press(move |_| dispatch.select_bedrock_instance(id_pick.clone()))
                .on_secondary_down(open_menu_at(menu_at))
                .on_pointer_enter(move |_| hovering.set(true))
                .on_pointer_leave(move |_| hovering.set(false))
                .child(BedrockContextMenu {
                    target: menu_target,
                    position: menu_at,
                })
                .child(
                    rect()
                        .width(Size::fill())
                        .height(Size::fill())
                        .position(Position::new_absolute())
                        .opacity(art_opacity)
                        .child(tile_art),
                )
                .child(
                    rect()
                        .vertical()
                        .width(Size::fill())
                        .height(Size::fill())
                        .padding(12.)
                        .spacing(5.)
                        .main_align(Alignment::End)
                        .corner_radius(rounded(16.))
                        .border(border.alignment(BorderAlignment::Inner))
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
                                .text(inst.name.clone())
                                .font_size(text_size(22.))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .max_lines(1)
                                .color(Color::WHITE),
                        )
                        .child(
                            label()
                                .text(format!("{} · {}", inst.version, status_word))
                                .font_size(text_size(11.))
                                .max_lines(1)
                                .text_overflow(TextOverflow::Ellipsis)
                                .color(colors::on_media().with_a(150)),
                        ),
                )
                .into_element()
        } else {
            let background = if selected {
                colors::brand().with_a(36)
            } else if hovered {
                colors::component_bg_hover()
            } else {
                colors::component_bg()
            };
            let border_color = if selected {
                colors::brand()
            } else if hovered {
                colors::component_border_hover()
            } else {
                colors::component_border()
            };

            rect()
                .key(inst.id.clone())
                .horizontal()
                .width(Size::fill())
                .height(Size::px(ROW_HEIGHT_PX))
                .padding(Gaps::new(0., 14., 0., 8.))
                .spacing(14.)
                .cross_align(Alignment::Center)
                .content(Content::Flex)
                .corner_radius(rounded(12.))
                .background(background)
                .border(border_all_color(1., border_color).alignment(BorderAlignment::Inner))
                .cursor(CursorIcon::Pointer)
                .on_press(move |_| dispatch.select_bedrock_instance(id_pick.clone()))
                .on_secondary_down(open_menu_at(menu_at))
                .on_pointer_enter(move |_| hovering.set(true))
                .on_pointer_leave(move |_| hovering.set(false))
                .child(BedrockContextMenu {
                    target: menu_target,
                    position: menu_at,
                })
                .child(
                    rect()
                        .width(Size::px(40.))
                        .height(Size::px(40.))
                        .corner_radius(rounded(8.))
                        .overflow(Overflow::Clip)
                        .child(tile_art),
                )
                .child(
                    rect()
                        .vertical()
                        .width(Size::flex(1.0))
                        .spacing(3.)
                        .child(
                            label()
                                .text(inst.name.clone())
                                .font_size(text_size(14.))
                                .font_weight(FontWeight::MEDIUM)
                                .max_lines(1)
                                .text_overflow(TextOverflow::Ellipsis)
                                .color(colors::fg_primary()),
                        )
                        .child(
                            label()
                                .text(format!("{} · Gala Client · {}", inst.version, status_word))
                                .font_size(text_size(12.))
                                .max_lines(1)
                                .text_overflow(TextOverflow::Ellipsis)
                                .color(colors::fg_secondary()),
                        ),
                )
                .child(
                    label()
                        .text(
                            inst.last_played
                                .as_deref()
                                .unwrap_or(t("oneclient.ui.last_played.never"))
                                .to_string(),
                        )
                        .font_size(text_size(12.))
                        .max_lines(1)
                        .color(colors::fg_secondary()),
                )
                .into_element()
        }
    }
}

fn bottom_border() -> Border {
    Border::new()
        .fill(colors::component_border())
        .width(BorderWidth {
            top: 0.,
            right: 0.,
            bottom: 1.,
            left: 0.,
        })
}

fn badge_pill(text: &str, bg: Color) -> Element {
    rect()
        .padding(Gaps::new_symmetric(4., 8.))
        .corner_radius(rounded(6.))
        .background(bg)
        .child(
            label()
                .text(text.to_string())
                .font_size(text_size(10.5))
                .font_weight(FontWeight::MEDIUM)
                .color(colors::on_media()),
        )
        .into_element()
}

fn meta_row(k: &str, v: &str) -> Element {
    rect()
        .horizontal()
        .width(Size::fill())
        .main_align(Alignment::SpaceBetween)
        .padding(Gaps::new_symmetric(9., 0.))
        .border(bottom_border())
        .child(
            label()
                .text(k.to_string())
                .font_size(text_size(13.))
                .color(colors::fg_secondary()),
        )
        .child(
            label()
                .text(v.to_string())
                .font_size(text_size(13.))
                .font_weight(FontWeight::MEDIUM)
                .color(colors::fg_primary()),
        )
        .into_element()
}

fn render_bedrock_sidebar(
    inst: Option<BedrockInstance>,
    sidebar_w: f32,
    status: oneclient_core::game::bedrock::BedrockStatus,
    wine_name: String,
    pack_count: usize,
    world_count: usize,
    dispatch: crate::Actions,
) -> Element {
    let Some(inst) = inst else {
        return rect().width(Size::px(sidebar_w)).into_element();
    };
    let gallery = use_version_art_gallery();
    let cover = inst
        .cover_path
        .as_deref()
        .map(PathBuf::from)
        .filter(|p| p.is_file());
    let side_art = DynamicArt::for_bedrock_version(
        &inst.version,
        &inst.art_asset,
        cover,
        false,
        &gallery,
    )
    .preview_edge(ART_PREVIEW_EDGE);
    let ver = inst.version.clone();
    let iid_settings = inst.id.clone();

    let d_launch = dispatch.clone();
    let d_stop = dispatch.clone();
    let folder = resolve_bedrock_folder(Some("com.mojang"));
    let desc_text = inst
        .description
        .clone()
        .unwrap_or_else(|| default_description_for_version(&inst.version));

    rect()
        .width(Size::px(sidebar_w))
        .min_width(Size::px(sidebar_w))
        .height(Size::fill())
        .vertical()
        .content(Content::Flex)
        .corner_radius(rounded(20.))
        .background(colors::page_elevated())
        .border(border_all_color(1., colors::component_border()))
        .overflow(Overflow::Clip)
        .child(
            rect()
                .width(Size::fill())
                .height(Size::px(184.))
                .child(
                    rect()
                        .width(Size::fill())
                        .height(Size::fill())
                        .position(Position::new_absolute())
                        .child(side_art),
                )
                .child(
                    rect()
                        .width(Size::fill())
                        .height(Size::fill())
                        .position(Position::new_absolute())
                        .layer(Layer::Relative(3))
                        .background(
                            LinearGradient::new()
                                .angle(0.)
                                .stop((colors::page_elevated().with_a(0), 40.))
                                .stop((colors::page_elevated().with_a(242), 100.)),
                        ),
                )
                .child(
                    rect()
                        .position(Position::new_absolute().top(14.).left(14.))
                        .layer(Layer::Relative(4))
                        .padding(Gaps::new_symmetric(5., 10.))
                        .corner_radius(rounded(8.))
                        .background(Color::from_af32rgb(0.66, 11, 16, 19))
                        .child(
                            label()
                                .text("Gala Client")
                                .font_size(text_size(11.))
                                .font_weight(FontWeight::MEDIUM)
                                .color(colors::on_media()),
                        ),
                ),
        )
        .child(
            rect()
                .vertical()
                .width(Size::fill())
                .height(Size::flex(1.0))
                .content(Content::Flex)
                .padding(Gaps::new(4., 22., 22., 22.))
                .spacing(16.)
                .child(
                    ScrollArea::new()
                        .width(Size::fill())
                        .height(Size::flex(1.0))
                        .scrollbar_gutter(true)
                        .spacing(14.)
                        .child(
                            rect()
                                .vertical()
                                .width(Size::fill())
                                .spacing(4.)
                                .child(
                                    label()
                                        .text(inst.name)
                                        .font_size(text_size(24.))
                                        .font_weight(FontWeight::SEMI_BOLD)
                                        .color(colors::fg_strong()),
                                )
                                .child(
                                    label()
                                        .text(format!("{} · Bedrock", inst.version))
                                        .font_size(text_size(13.))
                                        .color(colors::fg_secondary()),
                                ),
                        )
                        .child(
                            rect()
                                .vertical()
                                .width(Size::fill())
                                .child(meta_row("Minecraft", &inst.version))
                                .child(meta_row("Edition", "Bedrock (Gala Client)"))
                                .child(meta_row("Folder", &inst.folder_mode))
                                .child(meta_row("Runtime", &wine_name))
                                .child(meta_row(
                                    "Last played",
                                    inst.last_played.as_deref().unwrap_or("Never"),
                                ))
                                .child(meta_row(
                                    "Content",
                                    &format!("{pack_count} Packs · {world_count} Worlds"),
                                )),
                        )
                        .append_children((!inst.tags.is_empty()).then(|| {
                            rect()
                                .horizontal()
                                .width(Size::fill())
                                .content(Content::wrap_spacing(6.))
                                .spacing(6.)
                                .children(inst.tags.iter().map(|tag| {
                                    rect()
                                        .padding(Gaps::new_symmetric(3., 8.))
                                        .corner_radius(rounded(6.))
                                        .background(colors::component_bg())
                                        .border(border_all_color(1., colors::component_border()))
                                        .child(
                                            label()
                                                .text(tag.clone())
                                                .font_size(text_size(11.))
                                                .color(colors::fg_primary()),
                                        )
                                        .into_element()
                                }))
                                .into_element()
                        }))
                        .child(
                            label()
                                .text(desc_text)
                                .font_size(text_size(12.))
                                .color(colors::fg_secondary()),
                        )
                        .append_children(status.error.clone().map(|err| {
                            label()
                                .text(err)
                                .font_size(text_size(12.))
                                .color(colors::danger())
                                .into_element()
                        })),
                )
                .child(
                    rect()
                        .horizontal()
                        .width(Size::fill())
                        .content(Content::Flex)
                        .spacing(8.)
                        .child(
                            Button::new()
                                .primary()
                                .width(Size::flex(1.))
                                .enabled(!status.busy && !status.running)
                                .on_press(move |_| {
                                    if !status.busy && !status.running {
                                        d_launch.launch_bedrock(ver.clone());
                                    }
                                })
                                .text(if status.busy {
                                    format!("{}%", status.percent)
                                } else if status.running {
                                    "Running".to_string()
                                } else if inst.installed {
                                    "Launch".to_string()
                                } else {
                                    "Download & Launch".to_string()
                                }),
                        )
                        .maybe(status.running, |el| {
                            el.child(
                                Button::new()
                                    .danger()
                                    .icon()
                                    .tooltip("Stop Bedrock Client")
                                    .on_press(move |_| d_stop.stop_bedrock())
                                    .child(Icon::new(IconType::Square).size(16.)),
                            )
                        })
                        .child(
                            Button::new()
                                .secondary()
                                .icon()
                                .tooltip("Instance Overview, Logs, Packs & Settings")
                                .on_press(move |_| {
                                    let _ = RouterContext::get().push(Route::BedrockCluster {
                                        instance_id: iid_settings.clone(),
                                        tab: "overview".to_string(),
                                    });
                                })
                                .child(Icon::new(IconType::Settings01).size(16.)),
                        )
                        .maybe_child(folder.map(|f| {
                            crate::components::sized_open_folder_button(f, 16.)
                        })),
                ),
        )
        .into_element()
}

struct CreateBedrockModal {
    show: State<bool>,
    catalog: Vec<BedrockVersionEntry>,
    dispatch: crate::Actions,
}

impl PartialEq for CreateBedrockModal {
    fn eq(&self, other: &Self) -> bool {
        self.show == other.show && self.catalog.len() == other.catalog.len()
    }
}

impl Component for CreateBedrockModal {
    fn render(&self) -> impl IntoElement {
        let mut show = self.show;
        let catalog = self.catalog.clone();
        let dispatch = self.dispatch.clone();
        let mut step = use_state(|| 0usize);
        let folder_mode = use_state(|| "Shared".to_string());
        let search_ver = use_state(String::new);
        let mut version = use_state(|| {
            catalog
                .first()
                .map(|c| c.version.clone())
                .unwrap_or_else(|| "1.26.65.1".to_string())
        });
        let details = DetailsState::blank();
        let gallery = use_version_art_gallery();

        let entries: Vec<BedrockVersionEntry> = if catalog.is_empty() {
            [
                "1.26.65.1",
                "1.26.63.1",
                "1.26.60.5",
                "1.26.52.3",
                "1.26.42.1",
                "1.26.30.5",
                "1.26.21.1",
                "1.21.132.1",
                "1.21.124.2",
                "1.21.120.4",
            ]
            .into_iter()
            .map(|v| BedrockVersionEntry {
                version: v.to_string(),
                update_id: String::new(),
                channel: "GDK Release".to_string(),
                installed: false,
            })
            .collect()
        } else {
            catalog
        };

        let q = search_ver.read().trim().to_ascii_lowercase();
        let filtered: Vec<BedrockVersionEntry> = entries
            .into_iter()
            .filter(|e| q.is_empty() || e.version.to_ascii_lowercase().contains(&q))
            .collect();

        let cur_step = *step.read();
        let picked_ver = version.read().clone();
        let cur_folder = folder_mode.read().clone();
        let suggested_name = format!("{picked_ver} Bedrock");
        let typed_name = details.effective_name(&suggested_name);
        let display_title = if details.typed_name().is_empty() {
            suggested_name.clone()
        } else {
            typed_name.clone()
        };
        let description = details.description.read().trim().to_string();
        let tags = details.tags.read().clone();
        let bundled_asset = art_asset_for_version(&picked_ver, &display_title);

        let rail_art = DynamicArt::for_bedrock_version(
            &picked_ver,
            &bundled_asset,
            details.cover.read().clone(),
            true,
            &gallery,
        )
        .preview_edge(ART_PREVIEW_EDGE);
        let customize_art = DynamicArt::for_bedrock_version(
            &picked_ver,
            &bundled_asset,
            None,
            false,
            &gallery,
        );

        let subtitle = if description.is_empty() {
            format!("Gala Client · {picked_ver}")
        } else {
            description.clone()
        };

        let row_state = |idx: usize| -> RowState {
            if idx < cur_step {
                RowState::Done
            } else if idx == cur_step {
                RowState::Current
            } else {
                RowState::Pending
            }
        };

        let details_val = if cur_step < 3 {
            String::new()
        } else {
            let tag_count = tags.len();
            if tag_count > 0 {
                format!("{tag_count} tags")
            } else if !description.is_empty() {
                "Custom description".to_string()
            } else {
                "Optional".to_string()
            }
        };

        let rail_rows = vec![
            ("Type", "Gala Client".to_string(), row_state(0)),
            (
                "Folder",
                if cur_step >= 1 {
                    cur_folder.clone()
                } else {
                    String::new()
                },
                row_state(1),
            ),
            (
                "Version",
                if cur_step >= 2 {
                    picked_ver.clone()
                } else {
                    String::new()
                },
                row_state(2),
            ),
            ("Details", details_val, row_state(3)),
        ];

        let wizard_rail = rail(Rail {
            art: rail_art,
            title: display_title,
            subtitle,
            card: steps_card(rail_rows),
            tags: if cur_step == 3 { tags } else { Vec::new() },
        });

        let (title, sub_heading) = match cur_step {
            0 => (
                "Choose a type".to_string(),
                "Bedrock Edition runs exclusively with Gala Client injection, cosmetics, themes, and replays.".to_string(),
            ),
            1 => (
                "Choose a game folder".to_string(),
                "Where this Bedrock instance keeps its com.mojang packs, worlds, and Gala Client settings.".to_string(),
            ),
            2 => (
                "Choose a version".to_string(),
                "Pick any Minecraft Bedrock release; each version keeps its own artwork and downloads on first launch.".to_string(),
            ),
            _ => (
                "Name the instance".to_string(),
                "Everything here can be changed afterwards.".to_string(),
            ),
        };

        let name_problem = if details.typed_name().is_empty() {
            None
        } else {
            validate_instance_name(&details.typed_name()).err()
        };

        let body = match cur_step {
            0 => rect()
                .vertical()
                .width(Size::fill())
                .spacing(10.)
                .child(wide_card(WideCard {
                    icon: IconType::IconLogo,
                    title: "Gala Client".to_string(),
                    badge: Some("Recommended".to_string()),
                    blurb: if cfg!(target_os = "windows") {
                        "Full Gala Bedrock Client experience with native DirectX performance, animated cosmetics, HUD & Marketplace management.".to_string()
                    } else {
                        "Full Gala Bedrock Client experience with DXMT Metal acceleration, animated cosmetics, HUD & Marketplace management.".to_string()
                    },
                    meta: "Shares configs, com.mojang packs, worlds, and cosmetics across Gala Client Bedrock.".to_string(),
                    selected: true,
                    on_press: (|()| {}).into(),
                    trailing: None,
                }))
                .into_element(),
            1 => {
                let mut f_shared = folder_mode;
                let mut f_ded = folder_mode;
                rect()
                    .vertical()
                    .width(Size::fill())
                    .spacing(10.)
                    .child(wide_card(WideCard {
                        icon: IconType::Link03,
                        title: "Shared".to_string(),
                        badge: Some("Recommended".to_string()),
                        blurb: "Uses the shared Gala Bedrock com.mojang folder so your worlds, shaders, textures, and settings carry over.".to_string(),
                        meta: "Recommended for seamless pack and world sharing.".to_string(),
                        selected: cur_folder == "Shared",
                        on_press: (move |()| f_shared.set("Shared".to_string())).into(),
                        trailing: None,
                    }))
                    .child(wide_card(WideCard {
                        icon: IconType::Folder,
                        title: "Dedicated".to_string(),
                        badge: None,
                        blurb: "Marks this instance with its own custom display profile, artwork, tags, and independent server target.".to_string(),
                        meta: "Keeps its own instance settings and background.".to_string(),
                        selected: cur_folder == "Dedicated",
                        on_press: (move |()| f_ded.set("Dedicated".to_string())).into(),
                        trailing: None,
                    }))
                    .into_element()
            }
            2 => rect()
                .vertical()
                .width(Size::fill())
                .height(Size::fill())
                .content(Content::Flex)
                .spacing(12.)
                .child(
                    TextInput::new(search_ver)
                        .search()
                        .clearable()
                        .width(Size::fill())
                        .placeholder("Search versions")
                        .leading(Icon::new(IconType::SearchMd).size(14.)),
                )
                .child(
                    rect()
                        .width(Size::fill())
                        .height(Size::flex(1.0))
                        .corner_radius(rounded(12.))
                        .border(border_all_color(1., colors::component_border()))
                        .overflow(Overflow::Clip)
                        .child(
                            ScrollArea::new()
                                .width(Size::fill())
                                .height(Size::fill())
                                .scrollbar_gutter(true)
                                .spacing(0.)
                                .children(filtered.into_iter().map(|entry| {
                                    let selected = picked_ver == entry.version;
                                    let vc = entry.version.clone();
                                    rect()
                                        .horizontal()
                                        .width(Size::fill())
                                        .padding(Gaps::new_symmetric(11., 16.))
                                        .border(bottom_border())
                                        .cross_align(Alignment::Center)
                                        .main_align(Alignment::SpaceBetween)
                                        .background(if selected {
                                            colors::component_bg()
                                        } else {
                                            Color::TRANSPARENT
                                        })
                                        .cursor(CursorIcon::Pointer)
                                        .on_press(move |_| version.set(vc.clone()))
                                        .child(
                                            rect()
                                                .horizontal()
                                                .spacing(12.)
                                                .cross_align(Alignment::Center)
                                                .child(
                                                    label()
                                                        .text(if selected { "◉" } else { "○" })
                                                        .font_size(text_size(14.))
                                                        .color(if selected {
                                                            colors::brand()
                                                        } else {
                                                            colors::fg_secondary()
                                                        }),
                                                )
                                                .child(
                                                    label()
                                                        .text(entry.version)
                                                        .font_size(text_size(13.5))
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .color(colors::fg_primary()),
                                                ),
                                        )
                                        .child(
                                            rect()
                                                .horizontal()
                                                .spacing(6.)
                                                .child(badge_pill(&entry.channel, colors::page()))
                                                .child(badge_pill(
                                                    if entry.installed {
                                                        "Installed"
                                                    } else {
                                                        "Downloadable"
                                                    },
                                                    if entry.installed {
                                                        colors::success()
                                                    } else {
                                                        colors::page()
                                                    },
                                                )),
                                        )
                                        .into_element()
                                })),
                        ),
                )
                .into_element(),
            _ => details_body(
                details,
                suggested_name.clone(),
                None,
                customize_art,
                name_problem,
                Some(MAX_NAME_CHARS),
            ),
        };

        let note = match cur_step {
            0 => "Bedrock always launches with Gala Client integration.".to_string(),
            1 => "Shared carries over your Bedrock packs, skins, and worlds.".to_string(),
            2 => format!("{picked_ver} downloads automatically the first time you launch it."),
            _ => "The instance is created locally. Nothing is uploaded.".to_string(),
        };

        shell(Shell {
            rail: wizard_rail,
            eyebrow: None,
            title,
            subtitle: sub_heading,
            body,
            scrolls_itself: cur_step == 2,
            note,
            secondary_label: if cur_step == 0 {
                "Cancel".to_string()
            } else {
                "Back".to_string()
            },
            primary_label: if cur_step == 3 {
                "Create instance".to_string()
            } else {
                "Next".to_string()
            },
            primary_enabled: cur_step < 3 || name_problem.is_none(),
            primary_busy: false,
            on_close: (move |()| show.set(false)).into(),
            on_secondary: (move |()| {
                if cur_step == 0 {
                    show.set(false);
                } else {
                    step.set(cur_step - 1);
                }
            })
            .into(),
            on_primary: (move |()| {
                if cur_step < 3 {
                    step.set(cur_step + 1);
                } else {
                    dispatch.create_bedrock_instance_detailed(
                        details.effective_name(&suggested_name),
                        picked_ver.clone(),
                        details.description_value(),
                        details.tags.read().clone(),
                        details.cover.read().clone(),
                        cur_folder.clone(),
                    );
                    show.set(false);
                }
            })
            .into(),
        })
    }
}
