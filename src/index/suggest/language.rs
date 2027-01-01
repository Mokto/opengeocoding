use super::*;

fn translated<'a>(
    primary: &'a str,
    pairs: impl Iterator<Item = (&'a str, &'a str)>,
    tag: &str,
) -> &'a str {
    let base = tag.split_once('-').map(|(base, _)| base);
    let mut fallback = primary;
    for (language, name) in pairs {
        if language.eq_ignore_ascii_case(tag) {
            return name;
        }
        if base.is_some_and(|b| language.eq_ignore_ascii_case(b)) {
            fallback = name;
        }
    }
    fallback
}

impl Index {
    // The landmark search map retains only the default name. Locate the other names
    // in the same file on the first localized landmark request.
    fn landmark_name_in(&self, id: usize, tag: &str) -> Option<&str> {
        let text = &self.landmark_text;
        let rows = self.suggest.landmark_rows.get_or_init(|| {
            std::str::from_utf8(text)
                .unwrap()
                .lines()
                .map(|line| {
                    let start = line.as_ptr().addr() - text.as_ptr().addr();
                    start..start + line.len()
                })
                .collect()
        });
        if rows.len() != self.landmarks.list.len() {
            return None;
        }
        let mut fields = std::str::from_utf8(&text[rows.get(id)?.clone()])
            .ok()?
            .split('\t');
        let primary = fields.nth(5)?;
        let pairs = fields.next()?.split(SEP).filter_map(|p| p.split_once('='));
        Some(translated(primary, pairs, tag))
    }

    fn name_in(&self, id: u32, tag: &str) -> Arc<str> {
        remember(&self.suggest.translated, (id, tag.into()), || {
            let place = &self.places[id as usize];
            translated(&place.primary, place.pairs(), tag).into()
        })
    }

    // Matching, repairs and deduplication all read the original display name. Only relabel
    // final selections, using the index's own IDs, never a caller-supplied key.
    pub(crate) fn localize(&self, s: &mut Suggestion, tag: &str) {
        let (_, key) = s.retrieval_id.split_once('/').unwrap();
        let (kind, rest) = key.split_at(1);
        let mut corrected = None;
        let place = match kind {
            "p" => rest.parse().unwrap(),
            "l" => {
                let id = rest.parse::<usize>().unwrap();
                let l = &self.landmarks.list[id];
                if let Some(name) = self.landmark_name_in(id, tag) {
                    s.display_name
                        .replace_range(..self.landmarks.name(l).len(), name);
                }
                l.place
            }
            "b" => {
                let b = &self.buildings[rest];
                let mut parts = vec![b.number.clone(), b.town.clone()];
                for id in self.chain(b.place) {
                    let p = &self.places[id as usize];
                    if p.named(name_key(&b.town)) {
                        parts[1] = self.name_in(id, tag).to_string();
                    } else if p.key() == "country" {
                        parts.push(self.name_in(id, tag).to_string());
                        break;
                    }
                }
                s.display_name = parts.join(", ");
                return;
            }
            "z" | "s" | "a" | "h" => {
                let Some((a, _)) = document_key(rest) else {
                    return;
                };
                let place = self.fast(a, "place") as u32;
                if kind == "z" {
                    place
                } else {
                    let (place, spatial) = self.suggestion_place(a, place, s.x, s.y);
                    if kind == "h" && place != NONE && !spatial {
                        corrected = self.house_chain(&self.chain(place), s.x, s.y);
                    }
                    place
                }
            }
            _ => return,
        };
        let mut parts = vec![];
        let push = |id, name| parts.push((id, name));
        if let Some(chain) = corrected {
            self.address_parts(&chain, false, &mut Map::new(), push);
        } else {
            self.label_parts(place, kind != "h", push);
        }
        let mut end = s.display_name.len();
        for (id, old) in parts.into_iter().rev() {
            let tail = &s.display_name[..end];
            // A house's postcode can interrupt the chain after its postal town.
            if kind == "h"
                && !tail.ends_with(old)
                && let Some((before, pc)) = tail.rsplit_once(", ")
                && self.own_postcode(s).is_some_and(|own| own == pc_norm(pc))
            {
                end = before.len();
            }
            let Some(prefix) = s.display_name[..end].strip_suffix(old) else {
                break;
            };
            if !prefix.is_empty() && !prefix.ends_with(", ") {
                break;
            }
            let start = prefix.len();
            if let Some(id) = id {
                s.display_name
                    .replace_range(start..end, &self.name_in(id, tag));
            }
            end = start.saturating_sub(2);
        }
    }
}
