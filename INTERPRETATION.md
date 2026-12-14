## 1. Problem Description

The task is to sell concert tickets to customers. Each ticket has a price, and each customer tells us the maximum amount they are willing to pay.

For every customer, we need to find the most expensive available ticket that does not cost more than their maximum price. If no ticket is affordable, we print `-1`. Once a ticket is sold, it must be removed so it cannot be sold again.

For example, if the ticket prices are `5 3 7 8 5` and the customer limits are `4 8 3`, the output is:

```
3
8
-1

```

The main challenge is finding the highest available ticket price that is still within the customer's limit, while also handling prices that appear more than once.

## 2. Algorithms

I implemented two different approaches using Rust's ordered B-tree collections.

### Algorithm 1 – BTreeMap

This is my main solution because the assigned topic is B-Trees.

I use a `BTreeMap` to store each ticket price and the number of tickets available at that price. The price is the key, and the number of tickets is the value.

At the beginning, I go through all ticket prices and count how many tickets have each price. This means that if several tickets have the same price, I store the price once and increase its count.

For each customer, I use `range(..=limit).next_back()` to find the highest ticket price that is not greater than the customer's limit. If a suitable price is found, I decrease its count by one and add that price to the answer. When the count becomes zero, I remove that price from the map. If no suitable ticket exists, I add `-1` to the answer.

### Algorithm 2 – BTreeSet

The second algorithm uses a `BTreeSet` to store the tickets.

Since a set cannot contain two identical entries, I store each ticket as a pair containing its price and a ticket number. The ticket number makes each entry unique, even when two tickets have the same price.

For each customer, I use `range(..=(limit, usize::MAX)).next_back()` to find the most expensive available ticket that is within the customer's limit. If a ticket is found, I remove that exact entry from the set and add its price to the answer. Otherwise, I add `-1`.

I used this approach to compare storing ticket prices with their frequencies against storing every ticket as a separate entry.

## 3. Correctness

Both algorithms choose the highest available ticket price that does not exceed the current customer's limit.

In the BTreeMap algorithm, the range includes prices up to the customer's limit. Taking the last entry in that range gives the largest price that is still affordable. The frequency is then decreased, so only one ticket is sold. If no tickets remain at that price, the entry is removed.

In the BTreeSet algorithm, the price and ticket number are stored together. The range finds the last entry whose price is within the customer's limit. Removing that pair sells only one ticket, while other tickets with the same price remain available.

Both algorithms process customers in the original input order. They also return `-1` when there is no affordable ticket. I added unit tests for the sample, repeated ticket prices, customers who cannot afford any ticket, choosing the highest suitable price, and cases where both algorithms should produce the same answers.

The benchmark also compares the result from each algorithm with the expected output from the downloaded CSES test files before measuring the execution time.

## 4. Time and Space Complexity

Let `n` be the number of tickets and `m` be the number of customers.

- BTreeMap: building the price counts takes O(n log n). Each customer search and ticket update takes O(log n).
- BTreeSet: inserting all tickets takes O(n log n). Each customer search and ticket removal takes O(log n).
- Total time complexity for both algorithms: O((n + m) log n).
- Space complexity: O(n) for both approaches.

The BTreeMap can store fewer entries when many tickets have the same price, because it stores one key with a count. The BTreeSet stores one entry for every ticket, using the ticket number to keep entries unique.

## 5. Benchmark Results

I tested both algorithms using all eleven CSES test inputs provided by the template.

Each algorithm was measured seven times for every test case, after one warm-up run. I used the median execution time to reduce the effect of temporary variations in execution time. Before measuring, the benchmark also checks that both algorithms produce the expected CSES output.

The benchmark lists the test files in alphabetical filename order. This is why `10.in` and `11.in` appear before `2.in`.

The benchmark results were:

**Test case 1 – `1.in`**

- Number of tickets: 10
- Number of customers: 10
- BTreeMap: 0.000 ms
- BTreeSet: 0.001 ms

**Test case 2 – `10.in`**

- Number of tickets: 200,000
- Number of customers: 200,000
- BTreeMap: 50.836 ms
- BTreeSet: 46.343 ms

**Test case 3 – `11.in`**

- Number of tickets: 3
- Number of customers: 4
- BTreeMap: 0.000 ms
- BTreeSet: 0.000 ms

**Test case 4 – `2.in`**

- Number of tickets: 10
- Number of customers: 10
- BTreeMap: 0.000 ms
- BTreeSet: 0.000 ms

**Test case 5 – `3.in`**

- Number of tickets: 200,000
- Number of customers: 200,000
- BTreeMap: 41.335 ms
- BTreeSet: 36.741 ms

**Test case 6 – `4.in`**

- Number of tickets: 200,000
- Number of customers: 200,000
- BTreeMap: 2.357 ms
- BTreeSet: 56.333 ms

**Test case 7 – `5.in`**

- Number of tickets: 200,000
- Number of customers: 200,000
- BTreeMap: 109.617 ms
- BTreeSet: 100.044 ms

**Test case 8 – `6.in`**

- Number of tickets: 1
- Number of customers: 2
- BTreeMap: 0.000 ms
- BTreeSet: 0.000 ms

**Test case 9 – `7.in`**

- Number of tickets: 199,999
- Number of customers: 1
- BTreeMap: 19.500 ms
- BTreeSet: 19.872 ms

**Test case 10 – `8.in`**

- Number of tickets: 200,000
- Number of customers: 200,000
- BTreeMap: 2.598 ms
- BTreeSet: 61.820 ms

**Test case 11 – `9.in`**

- Number of tickets: 199,998
- Number of customers: 199,998
- BTreeMap: 26.461 ms
- BTreeSet: 27.581 ms

The smaller test cases completed too quickly to show a useful difference at three decimal places. A displayed time of 0.000 ms does not mean that the algorithm took no time; it means the measured time was below the displayed precision.

For a comparison of the larger test cases, I calculated the median using the seven cases with around 200,000 tickets. The median was 26.461 ms for BTreeMap and 46.343 ms for BTreeSet. BTreeMap was faster in four of these seven cases, while BTreeSet was faster in the other three.

The results were not the same for every input. For example, BTreeMap was much faster in test cases `4.in` and `8.in`, while BTreeSet was faster in `10.in`, `3.in` and `5.in`. One possible reason for differences is how the ticket prices are distributed. BTreeMap groups tickets with the same price using a count, while BTreeSet stores each ticket separately. I have not measured the number of unique prices in each input, so I cannot say that this is the exact reason for those individual results.

Overall, BTreeMap had the lower median time across the large test cases in my benchmark. These timings depend on the input and the hardware used for testing, so they should be treated as measurements from my machine rather than universal performance results.

## 6. Conclusion

In this deliverable, I implemented two approaches for selling concert tickets using ordered B-tree collections.

The BTreeMap is my main solution because it stores ticket prices together with their available counts. The BTreeSet approach stores each ticket separately and uses a ticket number to handle duplicate prices.

Both algorithms produced the expected results in the benchmark checks. In my larger test cases, BTreeMap had a lower median execution time, although BTreeSet was faster on some inputs.

Through this task, I learned how to use ordered maps and sets, search for the largest value within a limit, and handle duplicate values while removing items after they are used.
