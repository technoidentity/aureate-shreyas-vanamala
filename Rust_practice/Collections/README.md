# Rust Collections and Algorithms

Standalone Rust programs demonstrating collections, ownership, generics,
searching, and sorting.

## Requirements

Install Rust and confirm that the compiler is available:

```bash
rustc --version
```

Run all commands below from the repository root.

These files are standalone programs outside Cargo's `src/bin/` directory.
Compile them directly with `rustc`. Build outputs are written to `/tmp`
to keep generated binaries out of Git.

```bash
mkdir -p /tmp/rust-collections
```

## Programs

### 1. Linked list — `linked_list.rs`

Demonstrates a linked list with front insertion using:

- `Option<Box<Node>>` for optional, owned links.
- `LinkedList::new()` to create an empty list.
- `push(value)` to insert at the front, using `Option::take()` to transfer the old head into the new node.
- References for traversal.
- `as_deref()` to borrow the next node.

Compile and run:

```bash
rustc --edition=2024 Rust_practice/Collections/linked_list.rs \
  -o /tmp/rust-collections/linked_list

/tmp/rust-collections/linked_list
```

Expected output after pushing `10`, `20`, then `30`:

```text
30
20
10
```

Each push becomes the new head and retains the existing nodes. Traversal borrows
the nodes without consuming the list. The three unit tests check an empty list,
the first push, and repeated pushes preserving all nodes in front-insertion order.

### 2. Merge sort — `merge_sort.rs`

Demonstrates recursive divide-and-conquer sorting and merging through a
temporary vector.

Compile and run:

```bash
rustc --edition=2024 Rust_practice/Collections/merge_sort.rs \
  -o /tmp/rust-collections/merge_sort

/tmp/rust-collections/merge_sort
```

Expected output:

```text
Unsorted: [38, 27, 43, 3, 9, 82, 10]
Sorted: [3, 9, 10, 27, 38, 43, 82]
```

The current implementation sorts `i32` values. Converting it to a generic
implementation and demonstrating other types remain follow-up work.

### 3. Hash table — `hashmap.rs`

Demonstrates a custom integer hash table with:

- Buckets selected using the remainder operation.
- Collision handling through multiple entries in a bucket.
- Duplicate-key prevention.
- Membership lookup.

Compile and run:

```bash
rustc --edition=2024 Rust_practice/Collections/hashmap.rs \
  -o /tmp/rust-collections/hashmap

/tmp/rust-collections/hashmap
```

Expected output:

```text
Bucket 2: [12, 17]
Bucket 4: [4]
Contains 17: true
Contains 22: false
```

The current implementation stores `usize` keys. A generic hash table
remains follow-up work.

### 4. Binary search — `binary_search.rs`

Demonstrates generic binary search using `T: Ord`.

The input must already be sorted. The function returns:

- `Some(index)` when the target exists.
- `None` when the target is absent.

Compile and run:

```bash
rustc --edition=2024 Rust_practice/Collections/binary_search.rs \
  -o /tmp/rust-collections/binary_search

/tmp/rust-collections/binary_search
```

Expected output:

```text
Binary search checks passed.
```

The program's `main()` contains assertions for present and missing targets.

### 5. Binary search tree — `bucket.rs`

Contains a generic binary search tree using:

- `Node<T>`.
- `T: Ord` for insertion.
- `Option<Box<Node<T>>>` for child nodes.
- In-order traversal.

Compile and run:

```bash
rustc --edition=2024 Rust_practice/Collections/bucket.rs \
  -o /tmp/rust-collections/bucket

/tmp/rust-collections/bucket
```

Expected traversal:

```text
1 2 3 5 8
```

The example ignores duplicate tree values. The file also contains an
additional integer hash-table definition that the demonstration does not use.

### 6. Argument parsing — `hash_tree.rs`

Despite its filename, this program currently demonstrates command-line
argument parsing, not a hash tree.

It requires a query and a file-path argument.

Compile and run:

```bash
rustc --edition=2024 Rust_practice/Collections/hash_tree.rs \
  -o /tmp/rust-collections/hash_tree

/tmp/rust-collections/hash_tree Rust Rust_practice/README.md
```

Expected output:

```text
Searching for 'Rust' in 'Rust_practice/README.md'
```

This program prints the parsed configuration; it does not search the file.

### 7. Text search — `minigrep.rs`

Demonstrates:

- Command-line configuration.
- Reading a file.
- Case-sensitive line searching.
- Error handling with `Result`.
- Unit tests.

Compile and create sample input:

```bash
rustc --edition=2024 Rust_practice/Collections/minigrep.rs \
  -o /tmp/rust-collections/minigrep

printf 'Rust is fast.\nLearning Rust.\nOther languages.\n' \
  > /tmp/rust-collections/sample.txt
```

Run:

```bash

```

The current minigrep file contains two unit tests.

Run the linked-list unit tests:

```bash
rustc --edition=2024 --test Rust_practice/Collections/linked_list.rs \
  -o /tmp/rust-collections/linked_list_tests

/tmp/rust-collections/linked_list_tests
```

A successful test command reporting zero tests does not demonstrate
algorithm correctness. Some current programs only contain demonstrations
or assertions inside `main()`.

## Formatting

Check formatting:

```bash
rustfmt --edition=2024 --check Rust_practice/Collections/*.rs
```

Apply formatting:

```bash
rustfmt --edition=2024 Rust_practice/Collections/*.rs
```
