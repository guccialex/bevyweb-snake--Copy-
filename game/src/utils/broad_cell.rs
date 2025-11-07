use crate::NarrowCell;
use bevy::prelude::*;
use std::collections::HashMap;
use std::collections::HashSet;

pub const BROAD_CELL_SIZE: i32 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BroadCell(i32, i32, i32);

impl BroadCell {
    pub fn get_broad_cells_in_group(&self, by: i32) -> Vec<BroadCell> {
        assert!(by != 0, "by must be non-zero");
        let anchor = self.turn_into_broader_phase_by(by);
        anchor.reverse_turn_into_broader_phase_by(by)
    }

    pub fn turn_into_broader_phase_by(&self, by: i32) -> BroadCell {
        assert!(by != 0, "by must be non-zero");
        let step = by.checked_abs().expect("by must not be i32::MIN");

        BroadCell(
            self.0.div_euclid(step) * step,
            self.1.div_euclid(step) * step,
            self.2.div_euclid(step) * step,
        )
    }

    pub fn reverse_turn_into_broader_phase_by(&self, by: i32) -> Vec<BroadCell> {
        assert!(by != 0, "by must be non-zero");
        let step = by.checked_abs().expect("by must not be i32::MIN");

        if self.0.rem_euclid(step) != 0
            || self.1.rem_euclid(step) != 0
            || self.2.rem_euclid(step) != 0
        {
            return Vec::new();
        }

        let end_x = self
            .0
            .checked_add(step - 1)
            .expect("broad cell range overflow");
        let end_y = self
            .1
            .checked_add(step - 1)
            .expect("broad cell range overflow");
        let end_z = self
            .2
            .checked_add(step - 1)
            .expect("broad cell range overflow");

        let mut out = Vec::with_capacity(
            (step as usize)
                .saturating_mul(step as usize)
                .saturating_mul(step as usize),
        );
        for x in self.0..=end_x {
            for y in self.1..=end_y {
                for z in self.2..=end_z {
                    out.push(BroadCell(x, y, z));
                }
            }
        }
        out
    }

    pub fn default() -> Self {
        BroadCell(0, 0, 0)
    }

    #[inline]
    pub fn from_narrow_cell(nc: &NarrowCell) -> Self {
        // Group 5x5x5 narrow cells into one broad cell via integer division
        BroadCell(
            nc.x().div_euclid(BROAD_CELL_SIZE),
            nc.y().div_euclid(BROAD_CELL_SIZE),
            nc.z().div_euclid(BROAD_CELL_SIZE),
        )
    }

    /// Returns the middle-most NarrowCell contained within this BroadCell bucket.
    /// For even `BROAD_CELL_SIZE`, this chooses the upper-middle index
    /// (i.e., start + size/2) along each axis.
    #[inline]
    pub fn to_middle_narrow_cell(&self) -> NarrowCell {
        let s = BROAD_CELL_SIZE;
        let base_x = self.0 * s;
        let base_y = self.1 * s;
        let base_z = self.2 * s;
        NarrowCell::new(base_x + s / 2, base_y + s / 2, base_z + s / 2)
    }

    pub fn to_position(&self) -> Vec3 {
        self.to_middle_narrow_cell().to_position()
    }

    pub fn from_position(pos: Vec3) -> Self {
        let nc: NarrowCell = NarrowCell::from_position(pos);
        Self::from_narrow_cell(&nc)
    }

    /// Returns all BroadCells with Chebyshev distance < r from self (i.e. strictly closer than r).
    /// If r <= 0, returns an empty Vec.
    #[inline]
    pub fn get_all_broad_cells_closer_than_r(&self, r: i32) -> Vec<BroadCell> {
        if r <= 0 {
            return Vec::new();
        }
        let max_delta = r - 1;
        let mut out = Vec::with_capacity(((max_delta * 2 + 1).pow(3)) as usize);
        for dx in -max_delta..=max_delta {
            for dy in -max_delta..=max_delta {
                for dz in -max_delta..=max_delta {
                    if dx.abs().max(dy.abs().max(dz.abs())) < r {
                        out.push(BroadCell(self.0 + dx, self.1 + dy, self.2 + dz));
                    }
                }
            }
        }

        out.sort_by_key(|bc| {
            let dx = bc.0 - self.0;
            let dy = bc.1 - self.1;
            let dz = bc.2 - self.2;
            (
                dx.abs().max(dy.abs().max(dz.abs())), // primary: Chebyshev distance
                dy.abs(),                             // secondary: closeness on Y
                dz.abs(),                             // tertiary: closeness on Z
                dx.abs(),                             // quaternary: closeness on X
            )
        });

        out
    }
}
