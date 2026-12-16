use super::generated::{self, Variant};

fn title_case(id: &str) -> String {
    id.split('-')
        .map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn variant_label(v: &Variant) -> String {
    let Some(def) = generated::theme(v.theme) else { return v.key.to_string() };
    let base = def.name.map_or_else(|| title_case(def.id), str::to_string);
    if def.schemes.len() == 2 || def.pair.is_some() {
        format!("{base} {}", if v.scheme.is_light() { "Light" } else { "Dark" })
    } else {
        base
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_are_unique_and_readable() {
        let labels: Vec<String> = generated::VARIANTS.iter().map(variant_label).collect();
        let mut sorted = labels.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), labels.len());
        assert_eq!(variant_label(generated::variant("orrery-dark").unwrap()), "Orrery Dark");
        assert_eq!(variant_label(generated::variant("xcode-light").unwrap()), "Xcode Light");
        assert_eq!(variant_label(generated::variant("galaxy").unwrap()), "Galaxy");
        assert_eq!(variant_label(generated::variant("one-dark").unwrap()), "One Dark");
        assert_eq!(variant_label(generated::variant("dark").unwrap()), "Apple Dark");
    }
}
