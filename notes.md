# Heap Comparison: Fibonacci Heap vs. Binomial Heap

## Theory and hypothesis

### Expected time complexity

| Operation | Binomial | Fibonacci |
| --- | --- | --- |
| insert | O(log n) worst, O(1) amortized | O(1) |
| find-min | O(1) with a min pointer | O(1) |
| merge | O(log n) | O(1) |
| extract-min | O(log n) | O(log n) amortized |
| decrease-key | O(log n) | O(1) amortized |
| delete             | O(log n) | O(log n) amortized |

### Expected space complexity

| Metric | Binomial | Fibonacci |
| --- | --- | --- |
| Asymptotic Space | O(n) | O(n) |
| Pointers per Node | 3 (parent, child, sibling) | 4 (parent, child, left, right) |
| Extra Flags per Node | None | mark: boolean |