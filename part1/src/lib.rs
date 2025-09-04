/// Returns the sqrt of `n`
///
/// Using built-in square root functions is not allowed.
pub fn sqrt(n: u32) -> u32 {
    let mut ans: f64 = n as f64;
    for _i in 0..100 {
        let tmp = ans;
        ans = 0.5f64 * (tmp + (n as f64) / tmp);
    }
    return ans as u32;
}

/// Consumes a sorted list of integers and a query integer. Returns the index of the query integer
///
/// Note that a 3-valued comparison between numbers `a` and `b` can be done easily:
/// ```rust,ignore
/// match a.cmp(&b) {
///    std::cmp::Ordering::Less => { ... },
///    std::cmp::Ordering::Greater => { ... },
///    std::cmp::Ordering::Equal => { ... },
/// }
/// ```
pub fn binary_search(arr: &[i32], query: i32) -> Option<u32> {
    if arr.len() == 0 {
        return None;
    }
    let mut l: usize  = 0;
    let mut r: usize = arr.len()-1;
    while l <= r {
        let mid = (l + r) / 2;
        match arr[mid].cmp(&query) {
            std::cmp::Ordering::Less => {
                if mid == arr.len()-1 {
                    return None;
                }
                l = mid + 1;
            },
            std::cmp::Ordering::Greater => {
                if mid == 0 {
                    return None;
                }
                r = mid - 1;
            },
            std::cmp::Ordering::Equal => {
                return Some(mid as u32);
            }
        }
    }
    None
}

/// Consumes a list of numbers representing daily rainfall. The list may contain -999 signifying
/// the end of data of interest. Returns the average of non-negative values up to the first
/// occurrence of -999 (if it occurs). There may be negative numbers other -999 in the list.
/// Returns None if the average is incomputable.
///
/// example: rainfall([6, 8, -1, 1, -999, 4, 5, 6]) -> Some(5.0)
pub fn rainfall(values: &[i32]) -> Option<f64> {
    let mut cnt: i32 = 0;
    let mut total: i32 = 0;
    for elt in values {
        if *elt >= 0 {
            cnt += 1;
            total += *elt;
        }
        else if *elt == -999 {
            break;
        }
    }
    if total == 0 {
        None
    }
    else {
        return Some((total / cnt) as f64);
    }
    
}
