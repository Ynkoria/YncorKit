pub struct Unit {
    pub name: &'static str,
    factor: f64,
    offset: f64,
}

pub struct Category {
    pub name: &'static str,
    pub units: &'static [Unit],
}

impl Category {
    pub fn usual(&self) -> usize {
        let is_usual = |unit: &Unit| unit.factor == 1. && unit.offset == 0.;
        self.units.iter().position(is_usual).unwrap_or(0)
    }
}

const fn unit(name: &'static str, factor: f64) -> Unit {
    Unit { name, factor, offset: 0. }
}

pub const CATEGORIES: &[Category] = &[
    Category {
        name: "length",
        units: &[
            unit("mm", 0.001),
            unit("cm", 0.01),
            unit("m", 1.),
            unit("km", 1000.),
            unit("inch", 0.0254),
            unit("foot", 0.3048),
            unit("yard", 0.9144),
            unit("mile", 1609.344),
        ],
    },
    Category {
        name: "mass",
        units: &[
            unit("mg", 0.000_001),
            unit("g", 0.001),
            unit("kg", 1.),
            unit("tonne", 1000.),
            unit("ounce", 0.028_349_523_125),
            unit("pound", 0.453_592_37),
        ],
    },
    Category {
        name: "temperature",
        units: &[
            unit("celsius", 1.),
            Unit { name: "fahrenheit", factor: 5. / 9., offset: -160. / 9. },
            Unit { name: "kelvin", factor: 1., offset: -273.15 },
        ],
    },
    Category {
        name: "area",
        units: &[
            unit("cm2", 0.0001),
            unit("m2", 1.),
            unit("decare", 1000.),
            unit("hectare", 10_000.),
            unit("km2", 1_000_000.),
            unit("acre", 4046.856_422_4),
        ],
    },
    Category {
        name: "volume",
        units: &[
            unit("ml", 0.001),
            unit("liter", 1.),
            unit("m3", 1000.),
            unit("teaspoon", 0.005),
            unit("tablespoon", 0.015),
            unit("gallon", 3.785_411_784),
        ],
    },
    Category {
        name: "speed",
        units: &[
            unit("meter_second", 1.),
            unit("km_hour", 1. / 3.6),
            unit("mile_hour", 0.447_04),
            unit("knot", 1852. / 3600.),
        ],
    },
    Category {
        name: "data",
        units: &[
            unit("byte", 1.),
            unit("kb", 1024.),
            unit("mb", 1_048_576.),
            unit("gb", 1_073_741_824.),
            unit("tb", 1_099_511_627_776.),
        ],
    },
    Category {
        name: "time",
        units: &[
            unit("millisecond", 0.001),
            unit("second", 1.),
            unit("minute", 60.),
            unit("hour", 3600.),
            unit("day", 86_400.),
            unit("week", 604_800.),
        ],
    },
];

pub fn convert(value: f64, from: &Unit, to: &Unit) -> f64 {
    if from.name == to.name {
        return value;
    }
    let result = (value * from.factor + from.offset - to.offset) / to.factor;
    if result.abs() < 1e-11 { 0. } else { result }
}

#[cfg(test)]
mod tests {
    use crate::format_result;
    use super::{CATEGORIES, convert};

    fn converted(value: f64, from: &str, to: &str) -> String {
        let units = CATEGORIES.iter().flat_map(|category| category.units);
        let find = |name| units.clone().find(|unit| unit.name == name);
        let result = find(from).zip(find(to)).map(|(from, to)| convert(value, from, to));
        format_result(result.unwrap_or(f64::NAN), ".")
    }

    #[test]
    fn known_conversions_match() {
        assert_eq!(converted(1., "mile", "km"), "1.609344");
        assert_eq!(converted(100., "celsius", "fahrenheit"), "212");
        assert_eq!(converted(32., "fahrenheit", "celsius"), "0");
        assert_eq!(converted(0., "celsius", "kelvin"), "273.15");
        assert_eq!(converted(90., "km_hour", "meter_second"), "25");
        assert_eq!(converted(1., "gb", "mb"), "1024");
        assert_eq!(converted(1., "pound", "g"), "453.59237");
        assert_eq!(converted(2., "hectare", "decare"), "20");
    }
}
