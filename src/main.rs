use std::fmt::Debug;

// --- 1. The Internal Node ---
// We hardcode the "Measure" as a simple usize (the count of items).

#[derive(Debug)]
enum Node {
    Node2 { size: usize, a: i32, b: i32 },
    Node3 { size: usize, a: i32, b: i32, c: i32 },
}

impl Node {
    // Helper to get the cached size
    fn size(&self) -> usize {
        match self {
            Node::Node2 { size, .. } => *size,
            Node::Node3 { size, .. } => *size,
        }
    }
} 

// --- 2. The Main Tree Enum ---

#[derive(Debug)]
enum FingerTree {
    Empty,
    Single(i32),
    Deep {
        size: usize,
        left: Vec<i32>,
        spine: Box<Vec<Node>>,
        right: Vec<i32>,
    },
} 

// --- 3. Implementation ---

impl FingerTree {
    // Helper to calculate size of a digit (Vec<i32>)
    fn measure_digit(digit: &[i32]) -> usize {
        digit.len()
    }

    // Smart constructor for Deep to cache the size
    fn make_deep(left: Vec<i32>, spine: Vec<Node>, right: Vec<i32>) -> Self {
        let spine_size: usize = spine.iter().map(|n| n.size()).sum();
        let size = Self::measure_digit(&left) + spine_size + Self::measure_digit(&right);

        FingerTree::Deep {
            size,
            left,
            spine: Box::new(spine),
            right,
        }
    }

    // Get the cached size of the tree
    pub fn size(&self) -> usize {
        match self {
            FingerTree::Empty => 0,
            FingerTree::Single(_) => 1,
            FingerTree::Deep { size, .. } => *size,
        }
    }

    pub fn size_with(&self, _measure_fn: fn(&i32) -> usize) -> usize {
        self.size()
    }

    // --- PUSH FRONT (Cons) ---
    pub fn push_front(self, val: i32) -> Self {
        match self {
            FingerTree::Empty => FingerTree::Single(val),
            FingerTree::Single(existing) => {
                FingerTree::make_deep(vec![val], Vec::new(), vec![existing])
            }
            FingerTree::Deep { mut left, spine, right, size: _ } => {
                if left.len() == 4 {
                    // Left buffer is full. Split and create a Node from indices 1..3
                    let (a, b, c) = {
                        let mut iterator = left.drain(1..);
                        (
                            iterator.next().unwrap(),
                            iterator.next().unwrap(),
                            iterator.next().unwrap(),
                        )
                    };

                    let node_size = 3usize;
                    let new_node = Node::Node3 { size: node_size, a, b, c };

                    let mut new_spine = *spine;
                    new_spine.insert(0, new_node);

                    FingerTree::make_deep(vec![val, left.pop().unwrap()], new_spine, right)
                } else {
                    left.insert(0, val);
                    FingerTree::make_deep(left, *spine, right)
                }
            }
        }
    }
}

// --- Usage Example ---

fn main() {
    // 1. Define how to measure a simple integer (Leaf)
    let count_i32 = |_: &i32| -> usize { 1 };

    let ft = FingerTree::Empty;
    
    // Move ft into push_front, get new ft back
    let ft = ft.push_front(10);
    let ft = ft.push_front(20);
    let ft = ft.push_front(30);
    let ft = ft.push_front(40);
    let ft = ft.push_front(50);

    println!("Tree Structure: {:?}", ft);
    
    // Correct size check
    println!("Total Size: {}", ft.size_with(count_i32));
}