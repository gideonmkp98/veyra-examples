use super::*;
use crate::{
    catalog::Catalog,
    ui::{self, CREAM, GOLD, text},
};
use veyra::{Canvas, Color, ScrollState, SpriteDraw, Ui, UiControl, UiLayout};

impl Farm {
    pub fn field(
        &self,
        c: &mut Canvas,
        assets: &Catalog,
        queue: &mut Vec<SpriteDraw>,
        offset: Vec2,
        pos: Vec2,
    ) {
        let target = self.target(pos);
        for (i, (col, row, slot)) in self.plots.iter_cells().enumerate() {
            let at = self.plots.cell_center(col, row);
            let p = at - offset;
            let bounds = Rect::centered(p, Vec2::splat(self.plots.tile_size()));
            if let Some(plant) = slot {
                let frames = &assets.growth[plant.kind];
                let progress = plant.age / CROPS[plant.kind].seconds;
                let stage = (progress * (frames.len() - 1) as f32) as usize;
                if plant.watered {
                    c.fill_bounds(bounds, Color::rgba(37, 34, 36, 95));
                }
                queue.push(SpriteDraw::new(frames[stage], at + Vec2::new(0., 6.)));
                if plant.ready() || !plant.watered {
                    let color = if plant.ready() {
                        GOLD
                    } else {
                        Color::hex(0x71edff)
                    };
                    c.fill_rect(p.x - 3., p.y + 5., 6., 2., color);
                }
            }
            if target == Some(i) {
                c.stroke_bounds(bounds, 1., CREAM);
            }
        }
    }

    pub fn landmarks(&self, c: &mut Canvas, assets: &Catalog, offset: Vec2) {
        let Vec2 { x, y } = SHOP - offset;
        let wood = Color::hex(0x895034);
        let edge = Color::hex(0x56352c);
        c.fill_rect(x - 26., y - 36., 52., 36., edge);
        c.fill_rect(x - 23., y - 26., 46., 16., wood);
        c.fill_rect(x - 26., y - 10., 52., 8., wood);
        c.fill_rect(x - 27., y - 12., 54., 3., GOLD);
        for i in 0..3 {
            c.draw_sprite(
                &assets.store,
                assets.crops[i],
                Vec2::new(x - 16. + 16. * i as f32, y - 10.),
                false,
            );
        }
        for i in 0..9 {
            let left = x - 27. + i as f32 * 6.;
            let color = if i % 2 == 0 {
                Color::hex(0xd55e42)
            } else {
                CREAM
            };
            c.fill_rect(left, y - 38., 6., 12., color);
            c.fill_rect(left + 1., y - 26., 4., 2., color.scale_rgb(0.82));
        }
        ui::badge(c, x - 21., y - 52., 42., 16.);
        text(c, "SHOP", x - 12., y - 48., 1., CREAM);
        let field = self.position(WIDTH * HEIGHT - 1) - offset;
        ui::badge(c, field.x + 11., field.y - 16., 40., 16.);
        text(c, "FARM", field.x + 19., field.y - 12., 1., CREAM);
    }

    pub fn hud(&self, c: &mut Canvas, assets: &Catalog, pos: Vec2, u: &Ui) {
        let gold = format!("{}G", self.coins);
        let w = gold.len() as f32 * 6. + 62.;
        ui::badge(c, 164., 8., w, 25.);
        u.label_colored(c, Rect::new(173., 8., w - 46., 25.), &gold, GOLD);
        u.label(c, Rect::new(164. + w - 39., 8., 36., 25.), "I BAG");
        if let Some(i) = self.target(pos) {
            let y = c.height as f32 - 61.;
            let x = (c.width as f32 - 170.) / 2.;
            ui::badge(c, x, y, 170., 24.);
            let (icon, label) = match self.plots.cells()[i] {
                None => (
                    assets.seeds[self.selected],
                    format!(
                        "{} SEEDS  X{}",
                        CROPS[self.selected].name.trim_end_matches('S'),
                        self.seeds[self.selected]
                    ),
                ),
                Some(p) => {
                    let crop = &CROPS[p.kind];
                    let status = if p.ready() {
                        "RIPE".into()
                    } else if !p.watered {
                        "DRY".into()
                    } else {
                        format!("{} SEC", (crop.seconds - p.age).ceil() as u32)
                    };
                    (assets.crops[p.kind], format!("{} / {}", crop.name, status))
                }
            };
            c.draw_sprite(&assets.store, icon, Vec2::new(x + 15., y + 18.), false);
            u.label(c, Rect::new(x + 30., y, 140., 24.), &label);
        }
    }

    const ROW_H: f32 = 22.;
    const CONTENT: f32 = Self::ROW_H * 8.;
    pub fn list_bounds(c: &Canvas) -> Rect {
        let (x, y) = ui::panel_offset(c);
        Rect::new(x + 69., y + 86., 342., 132.)
    }
    pub fn items(&self, c: &Canvas, scroll: &ScrollState) -> Vec<UiControl> {
        let bounds = Self::list_bounds(c);
        let mut area = scroll.content_rect(bounds, Self::CONTENT);
        area.w -= 9.;
        let mut rows = UiLayout::vertical(area).with_spacing(0.);
        let mut items: Vec<_> = (0..8)
            .map(|i| UiControl::new(40 + i, rows.next_rect(Self::ROW_H)).clipped(bounds))
            .collect();
        items.push(UiControl::new(
            48,
            Rect::new(bounds.x + 244., bounds.y + 162., 98., 22.),
        ));
        items
    }
    pub fn scroll(&self, u: &Ui, c: &Canvas, scroll: &mut ScrollState, ctl: &mut Controls) {
        let bounds = Self::list_bounds(c);
        scroll.update(u, bounds, Self::CONTENT, Self::ROW_H);
        let step = ctl.select;
        if step != 0 {
            let next = (self.row as i32 + step).rem_euclid(8) as f32 * Self::ROW_H;
            scroll.offset = scroll.offset.clamp(next + Self::ROW_H - bounds.h, next);
        } else {
            let first = (scroll.offset / Self::ROW_H).ceil() as usize;
            let last = ((scroll.offset + bounds.h) / Self::ROW_H).floor() as usize - 1;
            let visible = self.row.clamp(first, last);
            if visible != self.row {
                ctl.select = visible as i32 - self.row as i32;
                ctl.confirm = false;
                ctl.interact = false;
            }
        }
    }
    pub fn choose(&self, row: usize, ctl: &mut Controls) {
        ctl.select = row as i32 - self.row as i32;
        ctl.confirm = true;
    }
    pub fn panel(
        &self,
        c: &mut Canvas,
        assets: &Catalog,
        herbs: usize,
        u: &mut Ui,
        scroll: &ScrollState,
    ) {
        let shop = self.panel == Some(Panel::Shop);
        let (x, y) = ui::panel_offset(c);
        let bounds = Self::list_bounds(c);
        let items = self.items(c, scroll);
        u.set_focus(items[self.row].id);
        u.dialog(
            c,
            Rect::new(x + 57., y + 29., 366., 253.),
            if shop { "VILLAGE SHOP" } else { "INVENTORY" },
        );
        u.label_colored(
            c,
            Rect::new(x + 336., y + 29., 83., 32.),
            &format!("{}G", self.coins),
            GOLD,
        );
        let mut headers =
            UiLayout::horizontal(Rect::new(bounds.x + 32., y + 62., 300., 24.)).with_spacing(0.);
        for (size, heading) in [
            (150., "ITEM"),
            (66., "BAG"),
            (80., if shop { "PRICE" } else { "DETAILS" }),
        ] {
            u.label_colored(c, headers.next_rect(size), heading, GOLD);
        }
        scroll.draw(c, bounds, Self::CONTENT, |c, _| {
            for (i, &item) in items[..8].iter().enumerate() {
                let row = item.bounds;
                u.button(c, item, "");
                let (sprite, name, count, value) = match i {
                    0..=2 => (
                        assets.seeds[i],
                        format!("{} SEEDS", CROPS[i].name.trim_end_matches('S')),
                        self.seeds[i],
                        CROPS[i].cost,
                    ),
                    3..=5 => (
                        assets.crops[i - 3],
                        CROPS[i - 3].name.to_owned(),
                        self.produce[i - 3],
                        CROPS[i - 3].value,
                    ),
                    6 => (assets.fish[0], "FISH".into(), self.fish, FISH_PRICE),
                    _ => (
                        assets.crystal,
                        "BLUE CRYSTAL".into(),
                        self.crystals,
                        GEM_PRICE,
                    ),
                };
                let detail = if shop {
                    format!("{}  {}G", if i < 3 { "BUY" } else { "SELL" }, value)
                } else if i < 3 {
                    format!("{} SEC", CROPS[i].seconds)
                } else {
                    format!("SELL  {}G", value)
                };
                c.draw_sprite(
                    &assets.store,
                    sprite.with_pivot(8, 8),
                    Vec2::new(row.x + 15., row.center().y),
                    false,
                );
                let mut cells = UiLayout::horizontal(row).with_spacing(0.);
                cells.space(32.);
                u.label(c, cells.next_rect(150.), &name);
                u.label(c, cells.next_rect(66.), &count.to_string());
                u.label(c, cells.next_rect(80.), &detail);
            }
        });
        scroll.scrollbar(c, &u.theme, bounds, Self::CONTENT);
        let status = if shop {
            if self.feedback.is_empty() {
                "BUY SEEDS / SELL GOODS ONE AT A TIME".to_owned()
            } else {
                self.feedback.to_owned()
            }
        } else {
            format!(
                "EQUIPPED / {}    QUEST HERBS / {}",
                CROPS[self.selected].name, herbs
            )
        };
        u.label_colored(c, Rect::new(bounds.x, y + 220., 342., 24.), &status, GOLD);
        u.label(
            c,
            Rect::new(bounds.x, y + 248., 244., 22.),
            if shop {
                "ARROWS / SELECT    ENTER / TRADE"
            } else {
                "ARROWS / SELECT    ENTER / EQUIP"
            },
        );
        u.button(c, items[8], "TAB / CLOSE");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scrolling_keeps_keyboard_selection_visible_without_trading() {
        let mut farm = Farm::new();
        farm.interact(SHOP + Vec2::new(0., 10.));
        let coins = farm.coins;
        let c = Canvas::new(480, 320);
        let mut scroll = ScrollState { offset: 44. };
        let mut ctl = Controls {
            confirm: true,
            ..Default::default()
        };
        farm.scroll(&Ui::new(), &c, &mut scroll, &mut ctl);
        farm.panel_input(&ctl);
        assert_eq!(farm.row, 2);
        assert_eq!(farm.coins, coins);
        let mut up = Controls {
            select: -1,
            ..Default::default()
        };
        farm.scroll(&Ui::new(), &c, &mut scroll, &mut up);
        assert_eq!(scroll.offset, 22.);
    }

    #[test]
    fn goods_in_the_inventory_cannot_be_equipped_as_seeds() {
        let mut farm = Farm::new();
        farm.inventory();
        farm.panel_input(&Controls {
            select: -1,
            confirm: true,
            ..Default::default()
        });
        assert!(farm.open());
        assert_eq!(farm.selected, 0);
    }
}
