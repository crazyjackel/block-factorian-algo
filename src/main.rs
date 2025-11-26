/// Converts a number to a vector of its digits.
fn get_digits(mut n: u32) -> Vec<u8> {
    let mut digits = Vec::new();
    while n > 0 {
        digits.push((n % 10) as u8);
        n = n / 10;
    }
    digits.reverse();
    return digits;
}

const FACT_DIGITS: [u32; 10] = [1, 1, 2, 6, 24, 120, 720, 5040, 40320, 362880];
const G_PLUS_2_TIMES_G_FACTORIAL: [u32; 10] = [2, 3, 8, 30, 144, 840, 5760, 40320, 322560, 3265920];
/// Returns the factorial of a digit.
fn digit_factorial(n: &u8) -> Option<u32> {
    if *n > 9 {
        return None;
    }
    return Some(FACT_DIGITS[*n as usize]);
}

const LOG_FACT_SMALL: [f64; 21] = [
    0.0 + f64::EPSILON,                // 0! = 1
    0.0 + f64::EPSILON,                // 1! = 1
    0.3010299956639812, // 2!
    0.7781512503836436, // 3!
    1.380211241711606,  // 4!
    2.0791812460476247, // 5!
    2.8573324964301075, // 6!
    3.702430536445525,  // 7!
    4.605520000828218,  // 8!
    5.559763032876794,  // 9!
    6.559763032876794,  // 10!
    7.6011557189621235, // 11!
    8.68033656421618,   // 12!
    9.793174123392349,  // 13!
    10.936742012167801, // 14!
    12.108236997351004, // 15!
    13.304685518580519, // 16!
    14.523166000039299, // 17!
    15.760912590556815, // 18!
    17.015288108841304, // 19!
    18.284840842293903, // 20!
];

/// Returns the number of digits in the factorial of n.
fn get_factorial_length(n: u32) -> f64 {
    // I haven't checked whether this is faster than just always computing
    // But it probably is.
    if (n as usize) < LOG_FACT_SMALL.len() {
        return LOG_FACT_SMALL[n as usize];
    }
    let mut sum_log10 = 0.0_f64;
    for i in 2..=n {
        sum_log10 += (i as f64).log10();
    }
    // For large n, this becomes an approximation.
    return sum_log10;
}

/// Sums the factorials of the digits in a vector.
fn digits_factorial_sum(digits: &Vec<u8>) -> u32 {
    let mut sum = 0;
    for digit in digits {
        sum += digit_factorial(&digit).expect("Digit is greater than 9");
    }
    return sum;
}

/// Converts a number to a vector of its factorial digits.
fn get_factorial_digits(n: u32) -> Vec<u8> {
    let mut digits = Vec::new();
    digits.push(1);
    for i in 2..=n {
        mul_digits(&mut digits, i);
    }
    return digits;
}

/// Multiplies a vector of digits by a multiplier.
fn mul_digits(digits: &mut Vec<u8>, multiplier: u32) {
    let mut carry = 0;
    for digit in digits.iter_mut().rev() {
        let product = (*digit as u32) * multiplier + carry;
        *digit = (product % 10) as u8;
        carry = product / 10;
    }
    while carry > 0 {
        digits.insert(0, (carry % 10) as u8);
        carry = carry / 10;
    }
}

/// Converts a digit vector to a u32 (returns None if it overflows).
fn digits_to_u32(digits: &Vec<u8>) -> Option<u32> {
    let mut result: u64 = 0;
    for k in 0..digits.len() {
        let i = digits.len() - (k + 1);
        result += digits[i] as u64 * 10_u64.pow(k as u32);
    }
    Some(result as u32)
}

/// Adds two vectors of digits together.
fn add_digits(digits: &mut Vec<u8>, addend: Vec<u8>) {
    let mut i: isize = digits.len() as isize - 1;
    let mut j: isize = addend.len() as isize - 1;
    let mut carry = 0;
    while i >= 0 && j >= 0 {
        let sum = digits[i as usize] as u32 + addend[j as usize] as u32 + carry;
        digits[i as usize] = (sum % 10) as u8;
        carry = sum / 10;
        i -= 1;
        j -= 1;
    }
    while j >= 0 {
        let sum = addend[j as usize] as u32 + carry;
        carry = sum / 10;
        digits.insert(0, (sum % 10) as u8);
        j -= 1;
    }
    while i >= 0 {
        let sum = digits[i as usize] as u32 + carry;
        carry = sum / 10;
        digits[i as usize] = (sum % 10) as u8;
        i -= 1;
    }
    while carry > 0 {
        digits.insert(0, (carry % 10) as u8);
        carry = carry / 10;
    }
}

fn subtract_digits(a: &[u8], b: &[u8]) -> Option<Vec<u8>> {
    if a.len() < b.len() || (a.len() == b.len() && a < b) {
        return None;
    }
    let mut out = Vec::with_capacity(a.len());
    let mut borrow = 0;
    for k in 0..a.len() {
        let i = a.len() - (k + 1);
        let j = b.len() as isize - (k + 1) as isize;

        let digit = a[i];
        let subtrahend_digit = if j < 0 { 0 } else { b[j as usize] };
        let mut difference = digit as i32 - subtrahend_digit as i32 - borrow;
        if difference < 0 {
            difference += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        out.push(difference as u8);
    }
    if borrow == 1 {
        return None;
    }
    while out.len() > 1 && *out.last().unwrap() == 0 {
        out.pop();
    }

    out.reverse();
    Some(out)
}

// A Factorion is a sequence of a group of digits.
// Ex: [[1],[4],[5]] is a factorion. 145 is a factorion.
// Ex: [[6], [4], [2], [3], [7], [4], [1, 8], [4], [7], [4], [1, 2], [2], [6]] is a factorion. 6402374184741226 is a factorion.
type BlockFactorion = Vec<Vec<u8>>;

/// A FactorionCandidate is a candidate for a factorion.
/// The candidate is of the form [D...][N][N+1]
/// Where N is the basis number, and D is a sequence of digits less than the free digits.
/// The FactorionCandidate precalculates the basis factorial digits, which is equal to (N+2)*N!
struct FactorionCandidate {
    free_digits: u32,
    basis: u32,
    basis_factorial_digits: Vec<u8>,
}

impl FactorionCandidate {
    fn with_basis(n: u32) -> Self {
        if n < 3 {
            panic!("Basis must be greater than 2. Log 10 of 0 is undefined. And values between 0 and 2 would have negative free digits.");
        }
        let digit_length = n.ilog10() + 1;
        let digit_length_succ = (n + 1).ilog10() + 1;

        let log10_n = ((n + 2) as f64).log10();
        let factorial_length = (get_factorial_length(n) + log10_n).ceil() as u32;
        let free_digits = factorial_length - (digit_length + digit_length_succ);

        let mut basis_factorial_digits = get_factorial_digits(n);
        mul_digits(&mut basis_factorial_digits, n + 2);

        Self {
            free_digits,
            basis: n,
            basis_factorial_digits,
        }
    }

    fn get_target_difference(&self) -> Option<u32> {
        let mut basis_digits = get_digits(self.basis); // [4]
        basis_digits.extend(get_digits(self.basis + 1)); // [4, 5]
        let n_for_comparison = basis_digits.len();
        let basis_factorial_digits_slice =
            &self.basis_factorial_digits[self.basis_factorial_digits.len() - n_for_comparison..];
        let difference = subtract_digits(&basis_digits, basis_factorial_digits_slice)?;
        let difference_u32 = digits_to_u32(&difference)?;
        Some(difference_u32)
    }

    fn is_factorion(&self, prepend: &Vec<u8>, additional_target: u32) -> bool {
        if let Some(difference) = self.get_target_difference() {
            let sum = digits_factorial_sum(prepend) + additional_target;
            // Sum must be equal to thye difference the first digits of the basis_factorial must be equal to the prepend
            sum == difference && &self.basis_factorial_digits[..prepend.len()] == prepend
        } else {
            false
        }
    }

    // fn is_factorion(&self, prepend: &Vec<u8>, additional_target: u32) -> bool {
    //     // Lets say that prepend is [1] and our digits are [4, 5].
    //     // We would then have the number 145.
    //     // 145 - 144 = 1, which is the digits factorial sum of [1].
    //     // Therefore, we would find that 145 is a factorion.
    //     // We can rewrite this as target (1) + (n+2)*N! has the same digits as prepend + [N][N+1]
    //     // In the case, we are checking if the target is a 2nd or higher degree Levit Block Factorion, we need to seperate
    //     // constructing the prepend and adding the target to the basis factorial digits.
    //     let basis_digits = get_digits(self.basis); // [4]
    //     let basis_succ_digits = get_digits(self.basis + 1); // [5]
    //     let mut result_digits = prepend.clone(); // [1]
    //     result_digits.extend(basis_digits);
    //     result_digits.extend(basis_succ_digits); // [1, 4, 5]

    //     let result_digits_sum = digits_factorial_sum(&prepend) + additional_target;
    //     let mut basis_factorial_digits_clone = self.basis_factorial_digits.clone(); // [1, 4, 4]
    //     add_digits(
    //         &mut basis_factorial_digits_clone,
    //         get_digits(result_digits_sum),
    //     ); // [1, 4, 5]

    //     return basis_factorial_digits_clone == result_digits;
    // }

    fn find_factorions(&self, additional_target: u32) -> Vec<BlockFactorion> {
        let mut factorions = Vec::new();

        // Get the target difference we need to achieve
        let target_difference = match self.get_target_difference() {
            Some(diff) => diff,
            None => return factorions,
        };

        // Base case: free_digits <= 2, try all single digits
        if self.free_digits <= PIVOT_FREE_DIGITS {
            for d in 0..10_u32.pow(self.free_digits as u32) {
                let digits = get_digits(d);
                if self.is_factorion(&digits, additional_target) {
                    let mut factorion = vec![digits];
                    factorion.push(get_digits(self.basis));
                    factorion.push(get_digits(self.basis + 1));
                    factorions.push(factorion);
                    println!("Found factorion");
                }
            }
            return factorions;
        }

        // Recursive case: free_digits > 2, decompose D into [D₂...][G][G+1]
        // Calculate what we need from prepend: target_difference - additional_target
        let remaining_target = target_difference.saturating_sub(additional_target);

        // Try each valid basis G where (G+2) × G! < remaining_target
        for g in 3..G_PLUS_2_TIMES_G_FACTORIAL.len() {
            // Check that (G+2) * G! < remaining_target
            let g_contribution_value = G_PLUS_2_TIMES_G_FACTORIAL[g];
            if g_contribution_value > remaining_target {
                break;
            }
            // @Todo: we could probably skip small G values when the remaining target is large enough.
            // For example, with N=30, our additional target is 3031. This G has 0 free digits. 
            // If the remaining target is greater than 89, then we can skip G values with 0 free digits.
            // If the remaining target is greater than 9!, then we can skip G values with 1 free digit.
            let new_target = remaining_target - g_contribution_value;
            let new_candidate = FactorionCandidate::with_basis(g as u32);
            let mut new_factorions = new_candidate.find_factorions(new_target);
            for factorion in &mut new_factorions {
                factorion.push(get_digits(self.basis));
                factorion.push(get_digits(self.basis + 1));
            }
            factorions.extend(new_factorions);
        }
        factorions
    }
}

const PIVOT_FREE_DIGITS: u32 = 2;

// A Block Factorion is a number whose Digits can be arranged into blocks.
// The sum of the factorials of those blocks are equal to the original number.
// Example:
// 145 = 1! + 4! + 5!
// 145 = 1 + 24 + 120
// 145 = 145
// Our Algorithm seeks to find arbitrary numbers that are Block Factorions.
// We do so by considering the property of factorials whereby
// N! + (N+1)! = (N+2) * N!
// 4! + 5! = 6 * 4! = 144
// In the case of 145, we can see that the result of 144 is off by 1 from the block factorion.
// The potential block factorions for this number depends on the free digit. []45
// By looping through the free digits, we can then check if the number is a block factorion
// by checking if the sum of the factorials of the free digits is equal to difference between the new number and the result.
// If our free digit space becomes too large, we can contstrain it further by selecting another (N, N+1) pair.
fn main() {
    // let n: u64 = 14;
    // let block_factorions = get_block_factorions(n);
    // println!("The block factorions for {} are: {:?}", n, block_factorions);

    // We are looking for block factorions of the form L = [D...][N][N+1] (Ex: [1][4][5] = 145)
    // This is because N! + (N+1)! = (N+2)N!, which provides good algorithmic search constraints.
    // Where D is a sequence of digits with length less than log10((N + 2)N!) - log10(N) - log10(N+1) (Ex: 145 has 3 digits, we subtract 2 to get 1)
    // And N is an Integer. (Generalization Homework for Gamma Function, where we consider digits to be an ordered set of complex numbers.)
    // Let us name these 1st degree Levitt Block Factorions.
    // We know that an L-candidate is a Levitt Block Factorial if one of the block factorial sums of D must be equal to L - (N+2)N! (Ex: 145 - (4+2)*4! = 145 - 144 = 1. If we find a block sum of D = 1, then we have found a Levitt Block Factorion.)
    // Furthermore, we can decompose D, when D's length is greater than 3 into the form [D2...][G][G+1],
    // where G is a choice Integer with (G+2)*G! being less than L - (N+2)N!
    // It would still follow that if one of the block factorial sums of D2 were to be equal to L - (N+2)N! - (G+2)*G!,
    // Then [D2...][G][G+1][N][N+1] would be a 2nd degree Levitt Block Factorion.
    // A Levitt Block Factorial, thus is a Block Factorion that can be represented as:
    // L = [D...][[Ni][Ni+1]...]
    // If there is an infinite number of Levit Block Factorions, we would prove that there is an infinite number of Block Factorions.
    // I conjecture that there is an infinite number of Levit Block Factorions.

    for n in 6..3000 {
        let candidate = FactorionCandidate::with_basis(n);
        let factorions = candidate.find_factorions(0);
        println!("The factorions for {} are: {:?}", n, factorions);
    }
}

mod tests {
    use super::*;

    #[test]
    fn test_get_digits() {
        assert_eq!(get_digits(123), vec![1, 2, 3]);
    }

    #[test]
    fn test_add_digits() {
        let mut digits = vec![1, 2, 3];
        add_digits(&mut digits, vec![4, 5, 6]);
        assert_eq!(digits, vec![5, 7, 9]);
    }

    #[test]
    fn test_add_digits_with_carry() {
        let mut digits = vec![9, 9, 9];
        add_digits(&mut digits, vec![1, 0, 0, 1]);
        assert_eq!(digits, vec![2, 0, 0, 0]);
    }

    #[test]
    fn test_subtract_digits() {
        assert_eq!(subtract_digits(&vec![1, 2, 3], &vec![4, 5, 6]), None);
        assert_eq!(
            subtract_digits(&vec![1, 2, 3], &vec![1, 2, 3]),
            Some(vec![0])
        );
        assert_eq!(
            subtract_digits(&vec![1, 2, 3], &vec![1, 2, 2]),
            Some(vec![1])
        );
        assert_eq!(subtract_digits(&vec![1, 2, 3], &vec![1, 2, 4]), None);
    }

    #[test]
    fn test_get_target_difference() {
        let candidate = FactorionCandidate::with_basis(4);
        assert_eq!(candidate.get_target_difference(), Some(1));
    }

    #[test]
    fn test_get_factorial_length() {
        assert_eq!(get_factorial_length(1).ceil() as u32, 1);
        assert_eq!(get_factorial_length(2).ceil() as u32, 1);
        assert_eq!(get_factorial_length(3).ceil() as u32, 1);
        assert_eq!(get_factorial_length(4).ceil() as u32, 2);
        assert_eq!(get_factorial_length(5).ceil() as u32, 3);
        assert_eq!(get_factorial_length(6).ceil() as u32, 3);
        assert_eq!(get_factorial_length(7).ceil() as u32, 4);
        assert_eq!(get_factorial_length(8).ceil() as u32, 5);
        assert_eq!(get_factorial_length(9).ceil() as u32, 6);
        assert_eq!(get_factorial_length(10).ceil() as u32, 7);
        assert_eq!(get_factorial_length(11).ceil() as u32, 8);
        assert_eq!(get_factorial_length(12).ceil() as u32, 9);
        assert_eq!(get_factorial_length(13).ceil() as u32, 10);
        assert_eq!(get_factorial_length(14).ceil() as u32, 11);
        assert_eq!(get_factorial_length(15).ceil() as u32, 13);
        assert_eq!(get_factorial_length(16).ceil() as u32, 14);
        assert_eq!(get_factorial_length(17).ceil() as u32, 15);
        assert_eq!(get_factorial_length(18).ceil() as u32, 16);
        assert_eq!(get_factorial_length(19).ceil() as u32, 18);
        assert_eq!(get_factorial_length(20).ceil() as u32, 19);
    }

    #[test]
    fn test_get_factorial_digits() {
        assert_eq!(get_factorial_digits(1), vec![1]);
        assert_eq!(get_factorial_digits(2), vec![2]);
        assert_eq!(get_factorial_digits(3), vec![6]);
        assert_eq!(get_factorial_digits(4), vec![2, 4]);
        assert_eq!(get_factorial_digits(5), vec![1, 2, 0]);
        assert_eq!(get_factorial_digits(6), vec![7, 2, 0]);
    }

    #[test]
    fn test_factorion_candidate_with_basis_0() {
        let candidate = FactorionCandidate::with_basis(3);
        assert_eq!(candidate.free_digits, 0);
        assert_eq!(candidate.basis_factorial_digits, vec![3, 0]);
    }

    #[test]
    fn test_factorion_candidate_with_basis() {
        let candidate = FactorionCandidate::with_basis(4);
        assert_eq!(candidate.free_digits, 1);
        assert_eq!(candidate.basis_factorial_digits, vec![1, 4, 4]);
        assert_eq!(candidate.is_factorion(&vec![1], 0), true);
        assert_eq!(candidate.is_factorion(&vec![2], 0), false);
    }

    #[test]
    fn test_factorion_candidate_with_basis_6() {
        let candidate = FactorionCandidate::with_basis(6);
        assert_eq!(candidate.free_digits, 2);
        assert_eq!(candidate.basis_factorial_digits, vec![5, 7, 6, 0]);
        let factorions = candidate.find_factorions(0);
        assert_eq!(factorions.len(), 0);
    }

    #[test]
    fn test_find_factorions() {
        let candidate = FactorionCandidate::with_basis(4);
        let factorions = candidate.find_factorions(0);
        assert_eq!(factorions, vec![vec![vec![1], vec![4], vec![5]]]);
    }
}
