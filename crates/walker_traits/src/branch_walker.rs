/// The `BranchWalker` trait defines a blueprint for walking through a structured space
/// (like trees or graphs) in a specific manner. Implementors of this trait can use it
/// to define depth-first or breadth-first walks, among others.
pub trait BranchWalker<S> {
    /// Represents the type of data associated with events that occur during the walk.
    type Data;

    /// Invoked to start the walk. This is typically called once before diving into the main loop.
    ///
    /// # Parameters
    /// - `s`: A reference to the space we're walking through.
    ///
    /// # Returns
    /// An optional event indicating the start of the walk.
    fn start(&mut self, s: &S) -> Option<BranchWalkerEvent<Self::Data>>;

    /// Tries to move downward in the structure while enqueueing nodes on the right (typically siblings) for later exploration.
    ///
    /// # Parameters
    /// - `s`: A reference to the space we're walking through.
    ///
    /// # Returns
    /// An optional event indicating the move action.
    fn down_enqueue_right(&mut self, s: &S) -> Option<BranchWalkerEvent<Self::Data>>;
    fn down_enqueue_self(&mut self, s: &S) -> Option<BranchWalkerEvent<Self::Data>>;

    /// Tries to move right in the structure and enqueues downward nodes (typically children) for later exploration.
    ///
    /// # Parameters
    /// - `s`: A reference to the space we're walking through.
    ///
    /// # Returns
    /// An optional event indicating the move action.
    fn right_enqueue_down(&mut self, s: &S) -> Option<BranchWalkerEvent<Self::Data>>;

    fn right_enqueue_self(&mut self, s: &S) -> Option<BranchWalkerEvent<Self::Data>>;
    /// Tries to move right in the structure without enqueueing nodes.
    ///
    /// # Parameters
    /// - `s`: A reference to the space we're walking through.
    ///
    /// # Returns
    /// An optional event indicating the move action.
    fn right_no_enqueue(&mut self, s: &S) -> Option<BranchWalkerEvent<Self::Data>>;

    /// Moves to the next node in the queue, representing either backtracking or proceeding to an enqueued node.
    ///
    /// During this operation, events can be emitted to signify moving back in the structure or arriving at a queued node.
    /// When a `None` is returned, it means the starting point of the walk has been reached, and no more events should be emitted.
    ///
    /// # Parameters
    /// - `s`: A reference to the space we're walking through.
    ///
    /// # Returns
    /// An optional dequeue event that details the nature of the move.
    fn dequeue(&mut self, s: &S) -> Option<DequeueEvent<BranchWalkerEvent<Self::Data>>>;
}

/// Represents various events that can occur during a walk using the `BranchWalker` trait.
pub enum BranchWalkerEvent<N> {
    /// Signifies the start of a node traversal.
    Start(N),
    /// Indicates the end of a branch during the traversal.
    EndBranch(N),
    /// Indicates the end of a leaf node during the traversal.
    EndLeaf(N),
}

/// Represents the type of movement action taken when dequeueing in the `BranchWalker` trait.
pub enum DequeueEvent<E> {
    /// Indicates moving back in the structure.
    Back(E),
    /// Signifies arriving at a previously enqueued node.
    Arrive(E),
}

/*
pub trait NextBranchWalker<S> {
    /// Represents the type of data associated with events that occur during the walk.
    type Data;

    /// Tries to move downward in the structure
    fn next_children(&mut self, s: &S) -> Option<Data>;

    /// Tries to move right in the structure
    fn next_sibling(&mut self, s: &S) -> Option<Data>;


}

pub trait NextBranchWalkerWithQueue<S> {
    fn enqueue_self(&mut self, s: &S);
    fn enqueue_next_sibling(&mut self, s: &S) -> Option<Data>;
    fn enqueue_next_children(&mut self, s: &S) -> Option<Data>;
    fn dequeue(&mut self, s: &S) -> Option<DequeueEvent<Self::Data>>;

}
*/
