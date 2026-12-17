//! Where things are along the exported lap. The editor places kerbs, walls and areas by
//! station (an element and a fraction of it); the contract also gives each as a distance
//! from the start line, which is where the exported road begins.

use serde_json::{Value, json};

use super::numbers::{DISTANCE_DIGITS, FRACTION_DIGITS, round};
use crate::editor::Editor;
use crate::export::ExportError;
use crate::layout::{Layout, Station, station_s};
use crate::track::Centreline;

/// The layout and the exported lap's start, for turning layout places into lap distances.
#[derive(Debug)]
pub struct Laps<'a> {
    /// The element ids, in layout order.
    ids: &'a [String],
    /// The layout the stations are on.
    layout: &'a Layout,
    /// Layout distance of the exported lap's start line, metres.
    start_s: f64,
    /// The exported lap's length, metres.
    lap_m: f64,
    /// Whether the lap is a circuit, so places past the start line wrap round it.
    closed: bool,
}

impl<'a> Laps<'a> {
    /// The laps of `editor`'s layout, measured along `road`, the exported lap.
    #[must_use]
    pub fn new(editor: &'a Editor, road: &Centreline) -> Self {
        // The lap starts at the road's first frame; find that on the layout. An open
        // road starts where the layout does.
        let closed = !road.is_open();
        let start = road.frames()[0].position;
        let start_s = if closed {
            editor.layout().position_of(start.x, -start.z, None).0
        } else {
            0.0
        };
        Self {
            ids: editor.document().ids(),
            layout: editor.layout(),
            start_s,
            lap_m: road.length(),
            closed,
        }
    }

    /// The lap distance of layout distance `layout_s`, wrapped round a circuit.
    #[must_use]
    pub fn lap_s(&self, layout_s: f64) -> f64 {
        let past = layout_s - self.start_s;
        if self.closed {
            past.rem_euclid(self.lap_m)
        } else {
            past
        }
    }

    /// The lap distance of `station`.
    ///
    /// # Errors
    /// [`ExportError::BadSetting`] when the station's element is not on the layout.
    pub fn station_s(&self, station: &Station) -> Result<f64, ExportError> {
        station_s(station, self.ids, self.layout)
            .map(|s| self.lap_s(s))
            .ok_or(ExportError::BadSetting("a station on the layout"))
    }

    /// `station` as a contract track reference: the element, the fraction and the lap distance.
    ///
    /// # Errors
    /// See [`Laps::station_s`].
    pub fn track_ref(&self, station: &Station) -> Result<Value, ExportError> {
        Ok(json!({
            "element": station.element,
            "fraction": round(station.fraction, FRACTION_DIGITS),
            "s": round(self.station_s(station)?, DISTANCE_DIGITS),
        }))
    }

    /// The lap range from `from` to `to`; the second is below the first when it wraps
    /// over the start line.
    ///
    /// # Errors
    /// See [`Laps::station_s`].
    pub fn range(&self, from: &Station, to: &Station) -> Result<Value, ExportError> {
        Ok(Self::range_s(self.station_s(from)?, self.station_s(to)?))
    }

    /// The range from lap distance `from` to `to`, as the contract's two numbers.
    #[must_use]
    pub fn range_s(from: f64, to: f64) -> Value {
        json!([round(from, DISTANCE_DIGITS), round(to, DISTANCE_DIGITS)])
    }

    /// The range of a span that starts `start_s` metres along the lap and runs
    /// `length_m`, both wrapped round a circuit.
    #[must_use]
    pub fn span(&self, start_s: f64, length_m: f64) -> Value {
        let wrap = |s: f64| {
            if self.closed {
                s.rem_euclid(self.lap_m)
            } else {
                s
            }
        };
        Self::range_s(wrap(start_s), wrap(start_s + length_m))
    }

    /// The id of the element lap distance `lap_s` falls in.
    #[must_use]
    pub fn element_at(&self, lap_s: f64) -> &str {
        // Back to a layout distance, then the last element that starts at or before it.
        let layout_s = (self.start_s + lap_s).rem_euclid(self.layout.length_m);
        let index = self
            .layout
            .element_starts
            .partition_point(|start| *start <= layout_s)
            .saturating_sub(1);
        &self.ids[index.min(self.ids.len() - 1)]
    }

    /// Every element's lap range and length, in layout order.
    #[must_use]
    pub fn element_ranges(&self) -> Vec<(Value, f64)> {
        (0..self.ids.len())
            .map(|i| {
                let start = self.layout.element_starts[i];
                let length = self.layout.element_length_m(i);
                let range = Self::range_s(self.lap_s(start), self.lap_s(start + length));
                (range, length)
            })
            .collect()
    }

    /// Whether the lap is a circuit.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// The exported lap's length, metres.
    #[must_use]
    pub fn lap_m(&self) -> f64 {
        self.lap_m
    }
}

#[cfg(test)]
mod tests;
