//! The flow graph of one callable (ADR 0158): start, steps, decisions, loops and exits drawn as
//! nodes and edges.
//!
//! A language pack reads the syntax tree and hands over a [`FlowItem`] tree that says only what
//! kind of statement stands where. This module turns it into a [`FlowGraph`]. Nodes carry line
//! ranges and no text, so the graph is the same for every language and the screen takes the words
//! from the source itself.

/// A range of lines of a file, zero-based and inclusive on both ends. `last` is never before
/// `first`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LineRange {
    /// First line.
    pub first: u32,
    /// Last line.
    pub last: u32,
}

impl LineRange {
    /// The range from `first` to `last`, with the ends put in order.
    #[must_use]
    pub fn new(first: u32, last: u32) -> Self {
        Self {
            first: first.min(last),
            last: first.max(last),
        }
    }

    /// The smallest range that covers both.
    #[must_use]
    pub fn join(self, other: Self) -> Self {
        Self {
            first: self.first.min(other.first),
            last: self.last.max(other.last),
        }
    }
}

/// One case of a `switch`: the statements that belong to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowCase {
    /// The statements of the case.
    pub items: Vec<FlowItem>,
}

/// A statement of a callable, as far as the flow is concerned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlowItem {
    /// A statement that continues with the next one.
    Step(LineRange),
    /// A condition with the statements of both ways; `otherwise` is empty without an `else`.
    Branch {
        /// The condition.
        condition: LineRange,
        /// All lines of the statement, with both ways.
        span: LineRange,
        /// The statements run when it holds.
        then: Vec<FlowItem>,
        /// The statements run when it does not hold.
        otherwise: Vec<FlowItem>,
    },
    /// A loop; `head` is the line with the condition or the iteration.
    Loop {
        /// The head of the loop.
        head: LineRange,
        /// All lines of the loop.
        span: LineRange,
        /// The statements of the body.
        body: Vec<FlowItem>,
    },
    /// A `switch` with its cases.
    Switch {
        /// The line with the value that is switched on.
        head: LineRange,
        /// All lines of the `switch`.
        span: LineRange,
        /// The cases in the order written.
        cases: Vec<FlowCase>,
        /// Whether a case catches every other value; without one the value may match none.
        has_default: bool,
    },
    /// A `try` with its handlers and its `finally` part. A simplification for the explanation: a
    /// `return` or `throw` inside the body goes straight to the end and does not run through the
    /// `finally` part.
    Try {
        /// All lines of the statement, with its handlers.
        span: LineRange,
        /// The guarded statements.
        body: Vec<FlowItem>,
        /// The statements of each handler.
        handlers: Vec<Vec<FlowItem>>,
        /// The statements run in every case; empty if there is no such part.
        finally: Vec<FlowItem>,
    },
    /// A statement that continues with the next one but is never merged with its neighbours,
    /// such as a `using` declaration.
    Alone(LineRange),
    /// A statement that runs its body inside a scope, such as `using`, `lock` or `with`; the body
    /// follows the head one by one.
    Scope {
        /// The head, with what the scope is opened on.
        head: LineRange,
        /// All lines of the statement, with its closing line.
        span: LineRange,
        /// The statements of the body.
        body: Vec<FlowItem>,
    },
    /// A return from the callable.
    Return(LineRange),
    /// A thrown exception that leaves the callable.
    Throw(LineRange),
    /// Leaves the innermost loop or `switch`.
    Break,
    /// Goes on with the next round of the innermost loop.
    Continue,
}

/// What a node of the graph stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowKind {
    /// The entry of the callable.
    Start,
    /// One or more statements that run one after the other.
    Step,
    /// A condition or a `switch` with several ways out.
    Decision,
    /// The head of a loop.
    Loop,
    /// The `try` of a `try` statement: the ways out are the body and the handlers.
    Guard,
    /// A `return`.
    Return,
    /// A `throw`.
    Throw,
    /// The exit of the callable.
    End,
}

/// The way an edge leaves its node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowEdgeKind {
    /// Goes on with what follows.
    Next,
    /// The condition holds, or the loop runs another round.
    Yes,
    /// The condition does not hold, or the loop is over.
    No,
    /// A case of a `switch` is taken.
    Case,
    /// An exception is handled.
    Handler,
    /// Back to the head of a loop. It replaces the way the node was left by (`Yes`, `No` or `Case`),
    /// so a screen that labels edges shows no label here; a `break` keeps its label.
    Back,
}

/// Index of a node in [`FlowGraph::nodes`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FlowNodeId(pub usize);

/// A node of the graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlowNode {
    /// What the node stands for.
    pub kind: FlowKind,
    /// The lines it stands for; `None` for the start and the end.
    pub lines: Option<LineRange>,
    /// All lines of the block that a decision, a loop or a guard heads, with its closing line;
    /// `None` for the other nodes.
    pub block: Option<LineRange>,
}

/// A directed edge of the graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlowEdge {
    /// The node it leaves.
    pub from: FlowNodeId,
    /// The node it enters.
    pub to: FlowNodeId,
    /// The way it leaves.
    pub kind: FlowEdgeKind,
}

/// The flow of one callable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowGraph {
    /// The nodes; the first is the start and the last is the end.
    pub nodes: Vec<FlowNode>,
    /// The edges.
    pub edges: Vec<FlowEdge>,
}

impl FlowGraph {
    /// Builds the graph of the statements `items` of one callable.
    #[must_use]
    pub fn build(items: &[FlowItem]) -> Self {
        let mut builder = Builder::default();
        let start = builder.node(FlowKind::Start, None);
        let open = builder.items(items, vec![Exit::new(start, FlowEdgeKind::Next)]);
        let end = builder.node(FlowKind::End, None);
        let leaving = std::mem::take(&mut builder.leaving);
        for exit in open.into_iter().chain(leaving) {
            builder.connect(&exit, end);
        }
        Self {
            nodes: builder.nodes,
            edges: builder.edges,
        }
    }
}

/// A way out of a node that does not lead anywhere yet.
#[derive(Debug, Clone, Copy)]
struct Exit {
    from: FlowNodeId,
    kind: FlowEdgeKind,
}

impl Exit {
    const fn new(from: FlowNodeId, kind: FlowEdgeKind) -> Self {
        Self { from, kind }
    }
}

/// The loop or `switch` that `break` and `continue` refer to.
#[derive(Default)]
struct Frame {
    /// The head of the loop; `None` for a `switch`, which has no next round.
    head: Option<FlowNodeId>,
    breaks: Vec<Exit>,
}

#[derive(Default)]
struct Builder {
    nodes: Vec<FlowNode>,
    edges: Vec<FlowEdge>,
    frames: Vec<Frame>,
    /// The nodes that leave the callable: the `return`s and `throw`s.
    leaving: Vec<Exit>,
}

impl Builder {
    fn node(&mut self, kind: FlowKind, lines: Option<LineRange>) -> FlowNodeId {
        self.nodes.push(FlowNode {
            kind,
            lines,
            block: None,
        });
        FlowNodeId(self.nodes.len().saturating_sub(1))
    }

    fn connect(&mut self, exit: &Exit, to: FlowNodeId) {
        self.edges.push(FlowEdge {
            from: exit.from,
            to,
            kind: exit.kind,
        });
    }

    /// A new node that every open way leads to.
    fn enter(&mut self, open: &[Exit], kind: FlowKind, lines: LineRange) -> FlowNodeId {
        let id = self.node(kind, Some(lines));
        for exit in open {
            self.connect(exit, id);
        }
        id
    }

    /// Like [`Self::enter`] for the head of a block that spans `span`.
    fn enter_block(
        &mut self,
        open: &[Exit],
        kind: FlowKind,
        lines: LineRange,
        span: LineRange,
    ) -> FlowNodeId {
        let id = self.enter(open, kind, lines);
        if let Some(node) = self.nodes.get_mut(id.0) {
            node.block = Some(span);
        }
        id
    }

    /// Emits `items` after the open ways `open` and returns the ways that are open afterwards.
    /// What follows a `return`, a `throw`, a `break` or a `continue` cannot run and is left out.
    fn items(&mut self, items: &[FlowItem], mut open: Vec<Exit>) -> Vec<Exit> {
        let mut index = 0;
        while let Some(item) = items.get(index) {
            if open.is_empty() {
                break;
            }
            index += 1;
            if let FlowItem::Step(first) = item {
                let (lines, taken) = run_of_steps(*first, items.get(index..).unwrap_or_default());
                index += taken;
                let id = self.enter(&open, FlowKind::Step, lines);
                open = vec![Exit::new(id, FlowEdgeKind::Next)];
            } else {
                open = self.item(item, open);
            }
        }
        open
    }

    fn item(&mut self, item: &FlowItem, open: Vec<Exit>) -> Vec<Exit> {
        match item {
            FlowItem::Step(lines) => {
                let id = self.enter(&open, FlowKind::Step, *lines);
                vec![Exit::new(id, FlowEdgeKind::Next)]
            }
            FlowItem::Branch {
                condition,
                span,
                then,
                otherwise,
            } => self.branch((*condition, *span), then, otherwise, &open),
            FlowItem::Loop { head, span, body } => self.looping((*head, *span), body, &open),
            FlowItem::Switch {
                head,
                span,
                cases,
                has_default,
            } => self.switching((*head, *span), cases, *has_default, &open),
            FlowItem::Try {
                span,
                body,
                handlers,
                finally,
            } => self.guarded(*span, (body, handlers, finally), &open),
            FlowItem::Scope { head, span, body } => {
                let id = self.enter_block(&open, FlowKind::Step, *head, *span);
                self.items(body, vec![Exit::new(id, FlowEdgeKind::Next)])
            }
            FlowItem::Alone(lines) => {
                let id = self.enter(&open, FlowKind::Step, *lines);
                vec![Exit::new(id, FlowEdgeKind::Next)]
            }
            FlowItem::Return(lines) => self.leave(FlowKind::Return, *lines, &open),
            FlowItem::Throw(lines) => self.leave(FlowKind::Throw, *lines, &open),
            FlowItem::Break => self.jump(open, false),
            FlowItem::Continue => self.jump(open, true),
        }
    }

    fn leave(&mut self, kind: FlowKind, lines: LineRange, open: &[Exit]) -> Vec<Exit> {
        let id = self.enter(open, kind, lines);
        self.leaving.push(Exit::new(id, FlowEdgeKind::Next));
        Vec::new()
    }

    fn branch(
        &mut self,
        (condition, span): (LineRange, LineRange),
        then: &[FlowItem],
        otherwise: &[FlowItem],
        open: &[Exit],
    ) -> Vec<Exit> {
        let decision = self.enter_block(open, FlowKind::Decision, condition, span);
        let mut after = self.items(then, vec![Exit::new(decision, FlowEdgeKind::Yes)]);
        after.extend(self.items(otherwise, vec![Exit::new(decision, FlowEdgeKind::No)]));
        after
    }

    fn looping(
        &mut self,
        (head, span): (LineRange, LineRange),
        body: &[FlowItem],
        open: &[Exit],
    ) -> Vec<Exit> {
        let id = self.enter_block(open, FlowKind::Loop, head, span);
        self.frames.push(Frame {
            head: Some(id),
            breaks: Vec::new(),
        });
        let end_of_body = self.items(body, vec![Exit::new(id, FlowEdgeKind::Yes)]);
        for exit in end_of_body {
            self.edges.push(FlowEdge {
                from: exit.from,
                to: id,
                kind: FlowEdgeKind::Back,
            });
        }
        let frame = self.frames.pop().unwrap_or_default();
        let mut after = vec![Exit::new(id, FlowEdgeKind::No)];
        after.extend(frame.breaks);
        after
    }

    fn switching(
        &mut self,
        (head, span): (LineRange, LineRange),
        cases: &[FlowCase],
        has_default: bool,
        open: &[Exit],
    ) -> Vec<Exit> {
        let id = self.enter_block(open, FlowKind::Decision, head, span);
        self.frames.push(Frame::default());
        let mut after = Vec::new();
        for case in cases {
            after.extend(self.items(&case.items, vec![Exit::new(id, FlowEdgeKind::Case)]));
        }
        if !has_default {
            after.push(Exit::new(id, FlowEdgeKind::No));
        }
        let frame = self.frames.pop().unwrap_or_default();
        after.extend(frame.breaks);
        after
    }

    fn guarded(
        &mut self,
        span: LineRange,
        (body, handlers, finally): (&[FlowItem], &[Vec<FlowItem>], &[FlowItem]),
        open: &[Exit],
    ) -> Vec<Exit> {
        let lines = covering(body, handlers).unwrap_or_default();
        let guard = self.enter_block(open, FlowKind::Guard, lines, span);
        let mut after = self.items(body, vec![Exit::new(guard, FlowEdgeKind::Next)]);
        for handler in handlers {
            after.extend(self.items(handler, vec![Exit::new(guard, FlowEdgeKind::Handler)]));
        }
        if finally.is_empty() {
            after
        } else {
            self.items(finally, after)
        }
    }

    /// `break` or `continue`: the open ways leave for the end of the innermost loop or `switch`, or
    /// for the head of the loop. Outside of both nothing is known, so the ways end here.
    fn jump(&mut self, open: Vec<Exit>, next_round: bool) -> Vec<Exit> {
        if next_round {
            let head = self.frames.iter().rev().find_map(|frame| frame.head);
            if let Some(head) = head {
                for exit in open {
                    self.edges.push(FlowEdge {
                        from: exit.from,
                        to: head,
                        kind: FlowEdgeKind::Back,
                    });
                }
            }
        } else if let Some(frame) = self.frames.last_mut() {
            frame.breaks.extend(open);
        }
        Vec::new()
    }
}

/// The lines of the steps that directly follow `first` in `rest`, joined, and how many there are.
fn run_of_steps(first: LineRange, rest: &[FlowItem]) -> (LineRange, usize) {
    let mut lines = first;
    let mut taken = 0;
    for item in rest {
        let FlowItem::Step(next) = item else { break };
        lines = lines.join(*next);
        taken += 1;
    }
    (lines, taken)
}

/// The lines that the first and the last statement of a `try` span, if there is any.
fn covering(body: &[FlowItem], handlers: &[Vec<FlowItem>]) -> Option<LineRange> {
    body.iter()
        .chain(handlers.iter().flatten())
        .filter_map(FlowItem::lines)
        .reduce(LineRange::join)
}

impl FlowItem {
    /// The lines of the statement itself; `None` for `break` and `continue`.
    fn lines(&self) -> Option<LineRange> {
        match self {
            Self::Step(lines)
            | Self::Alone(lines)
            | Self::Return(lines)
            | Self::Throw(lines)
            | Self::Loop { head: lines, .. }
            | Self::Scope { head: lines, .. }
            | Self::Switch { head: lines, .. }
            | Self::Branch {
                condition: lines, ..
            } => Some(*lines),
            Self::Try { body, handlers, .. } => covering(body, handlers),
            Self::Break | Self::Continue => None,
        }
    }
}
