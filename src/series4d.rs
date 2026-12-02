use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Series4D {
    pub name: String,
    pub frame_names: Vec<String>,
    pub frames: Vec<usize>,
}

impl Series4D {
    pub fn new(name: String, frame_names: Vec<String>) -> Self {
        Self {
            name,
            frame_names,
            frames: Vec::new(),
        }
    }

    /// Resolve `frame_names` against currently loaded volume names while preserving
    /// the exact user-specified frame order. Missing volumes are skipped cleanly.
    pub fn resolve(&mut self, vol_names: &[&str]) {
        self.frames.clear();
        for fname in &self.frame_names {
            if let Some(pos) = vol_names.iter().position(|&n| n == fname) {
                self.frames.push(pos);
            }
        }
    }

    /// Natural alphanumeric comparison so numeric runs sort as integers (`vp_2` < `vp_10`).
    pub fn natural_cmp(a: &str, b: &str) -> Ordering {
        let ab = a.as_bytes();
        let bb = b.as_bytes();
        let mut i = 0usize;
        let mut j = 0usize;
        while i < ab.len() && j < bb.len() {
            if ab[i].is_ascii_digit() && bb[j].is_ascii_digit() {
                let mut i_end = i;
                while i_end < ab.len() && ab[i_end].is_ascii_digit() {
                    i_end += 1;
                }
                let mut j_end = j;
                while j_end < bb.len() && bb[j_end].is_ascii_digit() {
                    j_end += 1;
                }
                let a_trim = &ab[i..i_end];
                let b_trim = &bb[j..j_end];
                let a_nz = a_trim.iter().position(|&c| c != b'0').unwrap_or(a_trim.len());
                let b_nz = b_trim.iter().position(|&c| c != b'0').unwrap_or(b_trim.len());
                let a_sig = &a_trim[a_nz..];
                let b_sig = &b_trim[b_nz..];
                let cmp = a_sig.len().cmp(&b_sig.len()).then_with(|| a_sig.cmp(b_sig));
                if cmp != Ordering::Equal {
                    return cmp;
                }
                // Equal numeric value; prefer fewer leading zeros first for determinism
                let len_cmp = (i_end - i).cmp(&(j_end - j));
                if len_cmp != Ordering::Equal {
                    return len_cmp;
                }
                i = i_end;
                j = j_end;
            } else {
                let ca = ab[i].to_ascii_lowercase();
                let cb = bb[j].to_ascii_lowercase();
                if ca != cb {
                    return ca.cmp(&cb);
                }
                if ab[i] != bb[j] {
                    return ab[i].cmp(&bb[j]);
                }
                i += 1;
                j += 1;
            }
        }
        ab.len().cmp(&bb.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_preserves_arbitrary_user_order_regardless_of_names() {
        let mut s = Series4D::new(
            "MyCustomAnim".to_string(),
            vec![
                "final_salt.sgy".to_string(),
                "alpha.sgy".to_string(),
                "missing.sgy".to_string(),
                "model_b.sgy".to_string(),
            ],
        );
        let vols = ["alpha.sgy", "model_b.sgy", "final_salt.sgy", "unrelated.sgy"];
        s.resolve(&vols);
        assert_eq!(s.frames, vec![2, 0, 1]);
    }

    #[test]
    fn natural_cmp_orders_numeric_suffixes_naturally() {
        let mut names = vec!["vp_10.sgy", "vp_2.sgy", "vp_1.sgy", "other.sgy"];
        names.sort_by(|a, b| Series4D::natural_cmp(a, b));
        assert_eq!(names, vec!["other.sgy", "vp_1.sgy", "vp_2.sgy", "vp_10.sgy"]);
    }
}
