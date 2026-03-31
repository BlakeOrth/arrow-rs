// Licensed to the Apache Software Foundation (ASF) under one
// or more contributor license agreements.  See the NOTICE file
// distributed with this work for additional information
// regarding copyright ownership.  The ASF licenses this file
// to you under the Apache License, Version 2.0 (the
// "License"); you may not use this file except in compliance
// with the License.  You may obtain a copy of the License at
//
//   http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing,
// software distributed under the License is distributed on an
// "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY
// KIND, either express or implied.  See the License for the
// specific language governing permissions and limitations
// under the License.

//! Geospatial statistics for Parquet files.
//!
//! This module provides functionality for working with geospatial statistics in Parquet files.
//! It includes support for bounding boxes and geospatial statistics in column chunk metadata.

use crate::{file::metadata::HeapSize, geospatial::bounding_box::BoundingBox};

// ----------------------------------------------------------------------
// Geospatial Statistics

/// Represents geospatial statistics for a Parquet column or dataset.
///
/// This struct contains metadata about the spatial characteristics of geospatial data,
/// including bounding box information and the types of geospatial geometries present.
/// It's used to optimize spatial queries and provide spatial context for data analysis.
///
/// # Examples
///
/// ```
/// use parquet::geospatial::statistics::GeospatialStatistics;
/// use parquet::geospatial::bounding_box::BoundingBox;
///
/// // Statistics with bounding box
/// let bbox = BoundingBox::new(0.0, 0.0, 100.0, 100.0);
/// let stats = GeospatialStatistics::new(Some(bbox), Some(vec![1, 2, 3]));
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Default)]
pub struct GeospatialStatistics {
    bbox: Option<BoundingBox>,
    geospatial_types: Option<Vec<i32>>,
}

impl GeospatialStatistics {
    /// Creates a new geospatial statistics instance with the specified data.
    pub fn new(bbox: Option<BoundingBox>, geospatial_types: Option<Vec<i32>>) -> Self {
        Self {
            bbox,
            geospatial_types,
        }
    }

    /// Optional list of geometry type identifiers, where `None` represents lack of information
    pub fn geospatial_types(&self) -> Option<&Vec<i32>> {
        self.geospatial_types.as_ref()
    }

    /// Optional bounding defining the spatial extent, where `None` represents a lack of information.
    pub fn bounding_box(&self) -> Option<&BoundingBox> {
        self.bbox.as_ref()
    }

    /// Merges `other` into this instance.
    ///
    /// Bounding boxes are expanded to encompass both, and geometry types are unioned.
    pub fn merge(&mut self, other: &GeospatialStatistics) {
        match (&mut self.bbox, &other.bbox) {
            (Some(a), Some(b)) => a.merge(b),
            (None, Some(b)) => self.bbox = Some(b.clone()),
            _ => {}
        }

        match (&mut self.geospatial_types, &other.geospatial_types) {
            (Some(a), Some(b)) => {
                for &t in b {
                    if !a.contains(&t) {
                        a.push(t);
                    }
                }
                a.sort();
            }
            (None, Some(b)) => self.geospatial_types = Some(b.clone()),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_geospatial_statistics_merge() {
        let mut a = GeospatialStatistics::new(
            Some(BoundingBox::new(0.0, 10.0, 0.0, 10.0)),
            Some(vec![1]),
        );
        let b = GeospatialStatistics::new(
            Some(BoundingBox::new(-5.0, 15.0, 2.0, 8.0)),
            Some(vec![1, 3]),
        );
        a.merge(&b);
        assert_eq!(
            a.bounding_box().unwrap(),
            &BoundingBox::new(-5.0, 15.0, 0.0, 10.0)
        );
        assert_eq!(a.geospatial_types().unwrap(), &vec![1, 3]);

        // Merge into empty
        let mut empty = GeospatialStatistics::new(None, None);
        empty.merge(&b);
        assert_eq!(empty.bounding_box(), b.bounding_box());
        assert_eq!(empty.geospatial_types(), b.geospatial_types());
    }
}

impl HeapSize for GeospatialStatistics {
    fn heap_size(&self) -> usize {
        self.bbox.heap_size() + self.geospatial_types.heap_size()
    }
}
