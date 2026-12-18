use crate::layout::{LogicalRect, Output};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Left,
    Right,
    Top,
    Bottom,
}

impl Edge {
    pub fn as_str(self) -> &'static str {
        match self {
            Edge::Left => "left",
            Edge::Right => "right",
            Edge::Top => "top",
            Edge::Bottom => "bottom",
        }
    }

    fn rank(self) -> u8 {
        match self {
            Edge::Left => 0,
            Edge::Right => 1,
            Edge::Top => 2,
            Edge::Bottom => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CornerAnchor {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Trigger {
    pub output_name: String,
    pub target_name: String,
    pub target_rect: LogicalRect,
    /// Edge of the triggering output where the blocked segment sits.
    pub edge: Edge,
    /// Secondary edge anchor (a corner on that output).
    pub corner: CornerAnchor,
    /// Global coordinate where the blocked segment starts (y for left/right edges, x for top/bottom).
    pub seg_start: i32,
    /// Length of the blocked segment along the edge.
    pub seg_len: i32,
    /// Thickness of the invisible trigger surface.
    pub width: i32,
}

impl Trigger {
    pub fn surface_size(&self) -> (i32, i32) {
        match self.edge {
            Edge::Left | Edge::Right => (self.width, self.seg_len),
            Edge::Top | Edge::Bottom => (self.seg_len, self.width),
        }
    }

    fn along_coordinate(&self, surface_x: f64, surface_y: f64) -> f64 {
        match self.edge {
            Edge::Left | Edge::Right => surface_y,
            Edge::Top | Edge::Bottom => surface_x,
        }
    }

    /// Computes the local pointer position on the target output for a pointer at
    /// (`surface_x`, `surface_y`) inside this trigger surface.
    pub fn warp_position(&self, surface_x: f64, surface_y: f64, margin: f64) -> (f64, f64) {
        let global_along = self.seg_start as f64 + self.along_coordinate(surface_x, surface_y);
        let margin = margin.max(0.0);
        let rect = self.target_rect;

        let (along_start, along_len, perp_len) = match self.edge {
            Edge::Left | Edge::Right => (rect.y, rect.height, rect.width),
            Edge::Top | Edge::Bottom => (rect.x, rect.width, rect.height),
        };

        let along_margin = margin.min(along_len as f64 / 2.0);
        let lo = along_start as f64 + along_margin;
        let hi = along_start as f64 + along_len as f64 - along_margin;
        let clamped = if hi < lo {
            lo
        } else {
            global_along.clamp(lo, hi)
        };
        let local_along = clamped - along_start as f64;

        let perp_margin = margin.min(perp_len as f64 / 2.0);
        let local_perp = match self.edge {
            Edge::Right | Edge::Bottom => perp_margin,
            Edge::Left | Edge::Top => perp_len as f64 - perp_margin,
        };

        match self.edge {
            Edge::Left | Edge::Right => (local_perp, local_along),
            Edge::Top | Edge::Bottom => (local_along, local_perp),
        }
    }

    pub fn describe(&self) -> String {
        let axis = match self.edge {
            Edge::Left | Edge::Right => 'y',
            Edge::Top | Edge::Bottom => 'x',
        };
        format!(
            "trigger on {} edge of {} {axis}=[{},{}) len={} width={} -> {}",
            self.edge.as_str(),
            self.output_name,
            self.seg_start,
            self.seg_start + self.seg_len,
            self.seg_len,
            self.width,
            self.target_name
        )
    }
}

pub fn find_triggers(outputs: &[Output], trigger_width: i32) -> Vec<Trigger> {
    let width = trigger_width.max(1);
    let mut triggers = Vec::new();

    for a in outputs {
        for b in outputs {
            if a.name == b.name {
                continue;
            }
            let ar = a.rect;
            let br = b.rect;

            // Horizontal neighbours: a immediately left of b with positive vertical overlap.
            let overlap_top = ar.y.max(br.y);
            let overlap_bottom = ar.bottom().min(br.bottom());
            if ar.right() == br.x && overlap_top < overlap_bottom {
                // Blocked part of a's right edge above b.
                if ar.y < br.y {
                    let seg_len = br.y - ar.y;
                    if seg_len > 0 {
                        triggers.push(Trigger {
                            output_name: a.name.clone(),
                            target_name: b.name.clone(),
                            target_rect: br,
                            edge: Edge::Right,
                            corner: CornerAnchor::Top,
                            seg_start: ar.y,
                            seg_len,
                            width,
                        });
                    }
                }
                // Blocked part of a's right edge below b.
                if br.bottom() < ar.bottom() {
                    let seg_start = br.bottom();
                    let seg_len = ar.bottom() - seg_start;
                    if seg_len > 0 {
                        triggers.push(Trigger {
                            output_name: a.name.clone(),
                            target_name: b.name.clone(),
                            target_rect: br,
                            edge: Edge::Right,
                            corner: CornerAnchor::Bottom,
                            seg_start,
                            seg_len,
                            width,
                        });
                    }
                }
                // Blocked part of b's left edge above a.
                if br.y < ar.y {
                    let seg_len = ar.y - br.y;
                    if seg_len > 0 {
                        triggers.push(Trigger {
                            output_name: b.name.clone(),
                            target_name: a.name.clone(),
                            target_rect: ar,
                            edge: Edge::Left,
                            corner: CornerAnchor::Top,
                            seg_start: br.y,
                            seg_len,
                            width,
                        });
                    }
                }
                // Blocked part of b's left edge below a.
                if ar.bottom() < br.bottom() {
                    let seg_start = ar.bottom();
                    let seg_len = br.bottom() - seg_start;
                    if seg_len > 0 {
                        triggers.push(Trigger {
                            output_name: b.name.clone(),
                            target_name: a.name.clone(),
                            target_rect: ar,
                            edge: Edge::Left,
                            corner: CornerAnchor::Bottom,
                            seg_start,
                            seg_len,
                            width,
                        });
                    }
                }
            }

            // Vertical neighbours: a immediately above b with positive horizontal overlap.
            let overlap_left = ar.x.max(br.x);
            let overlap_right = ar.right().min(br.right());
            if ar.bottom() == br.y && overlap_left < overlap_right {
                // Blocked part of a's bottom edge left of b.
                if ar.x < br.x {
                    let seg_len = br.x - ar.x;
                    if seg_len > 0 {
                        triggers.push(Trigger {
                            output_name: a.name.clone(),
                            target_name: b.name.clone(),
                            target_rect: br,
                            edge: Edge::Bottom,
                            corner: CornerAnchor::Left,
                            seg_start: ar.x,
                            seg_len,
                            width,
                        });
                    }
                }
                // Blocked part of a's bottom edge right of b.
                if br.right() < ar.right() {
                    let seg_start = br.right();
                    let seg_len = ar.right() - seg_start;
                    if seg_len > 0 {
                        triggers.push(Trigger {
                            output_name: a.name.clone(),
                            target_name: b.name.clone(),
                            target_rect: br,
                            edge: Edge::Bottom,
                            corner: CornerAnchor::Right,
                            seg_start,
                            seg_len,
                            width,
                        });
                    }
                }
                // Blocked part of b's top edge left of a.
                if br.x < ar.x {
                    let seg_len = ar.x - br.x;
                    if seg_len > 0 {
                        triggers.push(Trigger {
                            output_name: b.name.clone(),
                            target_name: a.name.clone(),
                            target_rect: ar,
                            edge: Edge::Top,
                            corner: CornerAnchor::Left,
                            seg_start: br.x,
                            seg_len,
                            width,
                        });
                    }
                }
                // Blocked part of b's top edge right of a.
                if ar.right() < br.right() {
                    let seg_start = ar.right();
                    let seg_len = br.right() - seg_start;
                    if seg_len > 0 {
                        triggers.push(Trigger {
                            output_name: b.name.clone(),
                            target_name: a.name.clone(),
                            target_rect: ar,
                            edge: Edge::Top,
                            corner: CornerAnchor::Right,
                            seg_start,
                            seg_len,
                            width,
                        });
                    }
                }
            }
        }
    }

    triggers.sort_by(|left, right| {
        left.output_name
            .cmp(&right.output_name)
            .then_with(|| left.edge.rank().cmp(&right.edge.rank()))
            .then_with(|| left.seg_start.cmp(&right.seg_start))
            .then_with(|| left.target_name.cmp(&right.target_name))
    });
    triggers
}

#[cfg(test)]
mod tests {
    use super::*;

    fn out(name: &str, x: i32, y: i32, width: i32, height: i32) -> Output {
        Output {
            name: name.to_string(),
            rect: LogicalRect {
                x,
                y,
                width,
                height,
            },
        }
    }

    #[test]
    fn equal_aligned_outputs_have_no_triggers() {
        let outputs = vec![
            out("DP-1", 0, 0, 1920, 1080),
            out("DP-2", 1920, 0, 1280, 720 + 360),
        ];
        assert!(find_triggers(&outputs, 2).is_empty());
    }

    #[test]
    fn left_output_taller_top_aligned() {
        let outputs = vec![
            out("DP-1", 0, 0, 1920, 1080),
            out("DP-2", 1920, 0, 1280, 720),
        ];
        let triggers = find_triggers(&outputs, 2);
        assert_eq!(triggers.len(), 1);
        let trigger = &triggers[0];
        assert_eq!(trigger.output_name, "DP-1");
        assert_eq!(trigger.target_name, "DP-2");
        assert_eq!(trigger.edge, Edge::Right);
        assert_eq!(trigger.corner, CornerAnchor::Bottom);
        assert_eq!(trigger.seg_start, 720);
        assert_eq!(trigger.seg_len, 360);
        assert_eq!(trigger.width, 2);
        assert_eq!(trigger.surface_size(), (2, 360));

        // Global y is clamped to the target's usable vertical range.
        assert_eq!(trigger.warp_position(1.0, 0.0, 4.0), (4.0, 716.0));
        assert_eq!(trigger.warp_position(0.0, 300.0, 4.0), (4.0, 716.0));
    }

    #[test]
    fn right_output_taller_extending_below() {
        let outputs = vec![
            out("DP-1", 0, 0, 1920, 1080),
            out("DP-2", 1920, 0, 1280, 1440),
        ];
        let triggers = find_triggers(&outputs, 2);
        assert_eq!(triggers.len(), 1);
        let trigger = &triggers[0];
        assert_eq!(trigger.output_name, "DP-2");
        assert_eq!(trigger.target_name, "DP-1");
        assert_eq!(trigger.edge, Edge::Left);
        assert_eq!(trigger.corner, CornerAnchor::Bottom);
        assert_eq!(trigger.seg_start, 1080);
        assert_eq!(trigger.seg_len, 360);
        assert_eq!(trigger.warp_position(1.0, 120.0, 4.0), (1916.0, 1076.0));
    }

    #[test]
    fn vertically_offset_output_produces_two_triggers() {
        let outputs = vec![
            out("DP-1", 0, 0, 1920, 1080),
            out("DP-2", 1920, 200, 1280, 720),
        ];
        let triggers = find_triggers(&outputs, 2);
        assert_eq!(triggers.len(), 2);
        assert_eq!(triggers[0].edge, Edge::Right);
        assert_eq!(triggers[0].corner, CornerAnchor::Top);
        assert_eq!(triggers[0].seg_start, 0);
        assert_eq!(triggers[0].seg_len, 200);
        assert_eq!(triggers[1].corner, CornerAnchor::Bottom);
        assert_eq!(triggers[1].seg_start, 920);
        assert_eq!(triggers[1].seg_len, 160);

        // A pointer on the top segment lands at the target's top margin.
        assert_eq!(triggers[0].warp_position(0.0, 100.0, 4.0), (4.0, 4.0));
        // A pointer on the bottom segment lands at the target's bottom margin.
        assert_eq!(triggers[1].warp_position(0.0, 80.0, 4.0), (4.0, 716.0));
    }

    #[test]
    fn multiple_outputs_detected_independently() {
        let outputs = vec![
            out("DP-1", 0, 0, 1920, 1080),
            out("DP-2", 1920, 0, 1280, 1080),
            out("DP-3", 3200, 0, 1080, 720),
        ];
        let triggers = find_triggers(&outputs, 2);
        assert_eq!(triggers.len(), 1);
        assert_eq!(triggers[0].output_name, "DP-2");
        assert_eq!(triggers[0].target_name, "DP-3");
        assert_eq!(triggers[0].edge, Edge::Right);
        assert_eq!(triggers[0].seg_start, 720);
        assert_eq!(triggers[0].seg_len, 360);
    }

    #[test]
    fn handles_negative_coordinates() {
        let outputs = vec![
            out("DP-1", -1920, 0, 1920, 1080),
            out("DP-2", 0, 0, 1280, 720),
        ];
        let triggers = find_triggers(&outputs, 2);
        assert_eq!(triggers.len(), 1);
        assert_eq!(triggers[0].edge, Edge::Right);
        assert_eq!(triggers[0].seg_start, 720);
        assert_eq!(triggers[0].warp_position(0.0, 20.0, 4.0), (4.0, 716.0));
    }

    #[test]
    fn stacked_outputs_wider_top_output() {
        let outputs = vec![
            out("DP-1", 0, 0, 1920, 1080),
            out("DP-2", 0, 1080, 1280, 720),
        ];
        let triggers = find_triggers(&outputs, 2);
        assert_eq!(triggers.len(), 1);
        let trigger = &triggers[0];
        assert_eq!(trigger.output_name, "DP-1");
        assert_eq!(trigger.target_name, "DP-2");
        assert_eq!(trigger.edge, Edge::Bottom);
        assert_eq!(trigger.corner, CornerAnchor::Right);
        assert_eq!(trigger.seg_start, 1280);
        assert_eq!(trigger.seg_len, 640);
        assert_eq!(trigger.surface_size(), (640, 2));
        assert_eq!(trigger.warp_position(10.0, 0.0, 4.0), (1276.0, 4.0));
    }

    #[test]
    fn stacked_outputs_wider_bottom_output() {
        let outputs = vec![
            out("DP-1", 0, 0, 1280, 1080),
            out("DP-2", 0, 1080, 1920, 720),
        ];
        let triggers = find_triggers(&outputs, 2);
        assert_eq!(triggers.len(), 1);
        let trigger = &triggers[0];
        assert_eq!(trigger.output_name, "DP-2");
        assert_eq!(trigger.target_name, "DP-1");
        assert_eq!(trigger.edge, Edge::Top);
        assert_eq!(trigger.corner, CornerAnchor::Right);
        assert_eq!(trigger.seg_start, 1280);
        assert_eq!(trigger.seg_len, 640);
        assert_eq!(trigger.warp_position(10.0, 0.0, 4.0), (1276.0, 1076.0));
    }

    #[test]
    fn margin_never_panics_on_tiny_target() {
        let trigger = Trigger {
            output_name: "DP-1".to_string(),
            target_name: "DP-2".to_string(),
            target_rect: LogicalRect {
                x: 0,
                y: 0,
                width: 5,
                height: 5,
            },
            edge: Edge::Right,
            corner: CornerAnchor::Top,
            seg_start: 0,
            seg_len: 10,
            width: 2,
        };
        assert_eq!(trigger.warp_position(0.0, 100.0, 10.0), (2.5, 2.5));
    }

    #[test]
    fn describe_is_human_readable() {
        let trigger = Trigger {
            output_name: "DP-1".to_string(),
            target_name: "DP-2".to_string(),
            target_rect: LogicalRect {
                x: 1920,
                y: 0,
                width: 1280,
                height: 720,
            },
            edge: Edge::Right,
            corner: CornerAnchor::Bottom,
            seg_start: 720,
            seg_len: 360,
            width: 2,
        };
        assert_eq!(
            trigger.describe(),
            "trigger on right edge of DP-1 y=[720,1080) len=360 width=2 -> DP-2"
        );
    }
}
