# Block Factorion Algorithm

An algorithm for finding **Levitt Block Factorions** (LBF) using a tree-based search with validation.

## Definitions

### Block Factorion
A **Block Factorion** is a number whose digits can be partitioned into blocks such that the sum of the factorials of those blocks equals the original number.

**Example:**
- 145 = 1! + 4! + 5! = 1 + 24 + 120 = 145

A Block Factorion is represented as a `Vec<Vec<u8>>` where each inner vector is a block of digits:
- `[[1], [4], [5]]` represents 145
- `[[6], [4], [2], [3], [7], [4], [1, 8], [4], [7], [4], [1, 2], [2], [6]]` represents 6402374184741226

### Levitt Block Factorion (LBF)
A **Levitt Block Factorion** is a Block Factorion of the form:
```
L = [D...][[Nᵢ][Nᵢ+1]...]
```
Where:
- `D` is a sequence of "free" digits (possibly empty)
- `[Nᵢ][Nᵢ+1]` are one or more pairs of consecutive integers at the end

**Degrees:**
- **1st degree:** `[D][N][N+1]` (e.g., `[1][4][5]` = 145)
- **2nd degree:** `[D₂...][G][G+1][N][N+1]` where D is decomposed
- **Higher degrees:** Continue recursively decomposing the prefix

### FactorionCandidate
A **FactorionCandidate** represents a candidate structure `[D...][N][N+1]` where:
- `N` is the **basis** number
- `D` is a sequence of digits with length ≤ **free_digits**
- Precalculates `(N+2) × N!` as `basis_factorial_digits`

**Properties:**
- `free_digits = ⌈log₁₀((N+2)N!)⌉ - ⌈log₁₀(N)⌉ - ⌈log₁₀(N+1)⌉`. Free digits is chosen as we are looking for near factorions.
- Represents how many digits we can "freely" choose for D

## Core Mathematical Property

The algorithm uses the factorial identity as means to minimize search space.
```
N! + (N+1)! = (N+2) × N!
```

**Example:** 4! + 5! = 24 + 120 = 144 = 6 × 4!

This constrains the search by fixing the suffix `[N][N+1]` and searching only over prefix digits `D`.

The benefits of this is that we can focus exclusively on the last two digits of the block factorial and find a target_difference. [4][5] - [4][4] = [0][1]. 45 - 44 = 1

In this case, we know that we just have to construct the remainder of D, such that its sum of factorials equals 1.

## Tree-Based Search Algorithm

The search is driven by computing a **target_difference** from the last two digits and finding D such that the sum of factorials of D's blocks equals this difference.

### Search Tree Structure

The tree branches on:
1. **Leaf nodes (free_digits <= 2):** Try all possible digit sequences for D and check if their factorial sum equals the target_difference
2. **Internal nodes (free_digits > 2):** Decompose D into `[D₂...][G][G+1]` by choosing a basis `G` where `(G+2) × G! < target_difference`, then recursively search for `D₂` with the reduced target

### Algorithm Steps

#### 1. Initialize Candidate and Compute Target
```rust
candidate = FactorionCandidate::with_basis(N)
```
Computes:
- `free_digits`: Number of digits available for D
- `basis_factorial_digits = (N+2) × N!` (e.g., for N=4: [1,4,4] = 144)
- **target_difference**: The difference between `[N][N+1]` and the last two digits of `basis_factorial_digits`

**Example (N=4):**
- `basis_factorial_digits = [1, 4, 4]` (144)
- Last two digits of candidate: `[4, 5]` (from [N][N+1])
- **target_difference = [4, 5] - [4, 4] = [0, 1] = 1**
- We need to find D such that `sum(factorials of D's blocks) = 1`

#### 2. Tree Search

The search finds all ways to partition D into blocks whose factorial sums equal the target_difference.

**Base Case (free_digits <= 2):**
```
For each possible digit sequence d for D (length ≤ free_digits):
    if sum(factorials of d's blocks) == target_difference:
        add [blocks of d, [N], [N+1]] to results
```

**Recursive Case (free_digits > 2):**
```
For each valid basis G where (G+2) × G! < target_difference:
    new_candidate = FactorionCandidate::with_basis(G)
    new_target = target_difference - (G+2) × G!
    sub_factorions = new_candidate.find_factorions(new_target)
    
    For each sub_factorion in sub_factorions:
        add [sub_factorion..., [N], [N+1]] to results
```

#### 3. Validation

The `is_factorion(prepend, additional_target)` function validates by:
1. Constructing the full number: `result_digits = prepend || [N] || [N+1]`
2. Computing what the factorial sum should produce: `basis_factorial_digits + factorial_sum(prepend) + additional_target`
3. **Validating:** The computed digits match `result_digits`

**Example (N=4, prepend=[1], additional_target=0):**
- `result_digits = [1, 4, 5]` (the number 145)
- `factorial_sum = 1! = 1`
- `basis_factorial_digits = [1, 4, 4]` (144)
- `[1, 4, 4] + [1] = [1, 4, 5]` ✓ Valid!
- This works because `target_difference = 1` and `1! = 1`

### Search Tree Example

**Basis N=4 (1st degree):**
```
FactorionCandidate(N=4)
├─ basis_factorial_digits = [1, 4, 4] (144)
├─ Last two digits: [4, 5]
├─ target_difference = [4, 5] - [4, 4] = 1
└─ Search for D where sum(factorials of D's blocks) = 1
    │
    ├─ d=[0]: 0! = 1? Yes, but check full validation → 144 + 1 = 145? No (digit mismatch)
    ├─ d=[1]: 1! = 1? Yes → 144 + 1 = 145? ✓ Valid!
    ├─ d=[2]: 2! = 2? No (2 ≠ 1)
    └─ ... (d=[3] through d=[9])
```

**Higher-degree (free_digits > 2):**
```
FactorionCandidate(N=K, free_digits=3)
├─ target_difference = [K][K+1] - last_two_digits(basis_factorial)
└─ Search for D where sum(factorials of D's blocks) = target_difference
    │
    ├─ Try G=1: (1+2)×1! = 3
    │   └─ If 3 < target_difference:
    │       └─ new_target = target_difference - 3
    │       └─ Recursively search FactorionCandidate(N=1) with new_target
    │
    ├─ Try G=2: (2+2)×2! = 8
    │   └─ If 8 < target_difference:
    │       └─ new_target = target_difference - 8
    │       └─ Recursively search FactorionCandidate(N=2) with new_target
    │
    └─ ... (continue for valid G where (G+2)×G! < target_difference)
```

## Algorithm Complexity

The search space is constrained by:
- The number of valid basis values N
- The `free_digits` count limits branching
- Higher-degree searches require `(G+2) × G! < remaining_target`

## Conjecture

**There are infinitely many Levitt Block Factorions.**

If true, this implies infinitely many Block Factorions exist.

## Implementation Notes

- Uses digit vectors for arbitrary-precision arithmetic
- Precomputes logarithms of small factorials
- Validates by comparing digit vectors, not numeric values
- Supports recursive decomposition for higher-degree LBFs
