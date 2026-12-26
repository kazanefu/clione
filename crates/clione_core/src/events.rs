/// The messages of one tick and the absolute index of the first one.
#[derive(Clone, Debug, Eq, PartialEq)]
struct MessageBuffer<T> {
    items: Vec<T>,
    start_count: usize,
}

impl<T> Default for MessageBuffer<T> {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            start_count: 0,
        }
    }
}

impl<T> MessageBuffer<T> {
    pub(crate) fn clear(&mut self, start_count: usize) {
        self.items.clear();
        self.start_count = start_count;
    }
}

/// A queue of messages of one type.
///
/// Messages are kept until the end of the tick after the one in which they were
/// written. This gives every system a chance to read them, regardless of the order
/// in which writers and readers run. Each system that uses
/// [`SystemContext::message_reader`](crate::SystemContext::message_reader) sees
/// every message once.
#[derive(Debug)]
pub struct Messages<T> {
    buffers: [MessageBuffer<T>; 2],
    current: usize,
    message_count: usize,
}

impl<T> Default for Messages<T> {
    fn default() -> Self {
        Self {
            buffers: [MessageBuffer::default(), MessageBuffer::default()],
            current: 0,
            message_count: 0,
        }
    }
}

impl<T> Messages<T> {
    /// Appends a message to the current queue.
    pub fn write(&mut self, message: T) {
        self.buffers[self.current].items.push(message);
        self.message_count += 1;
    }

    /// Advances the queue to the next tick, discarding messages from the tick before.
    ///
    /// [`App`](crate::App) calls this at the end of every tick.
    pub fn update(&mut self) {
        self.current = 1 - self.current;

        let buffer = &mut self.buffers[self.current];
        buffer.clear(self.message_count);
        buffer.start_count = self.message_count;
    }

    /// Appends a message. Legacy name of [`Messages::write`].
    pub fn send(&mut self, message: T) {
        self.write(message);
    }

    /// Iterates over the part of one buffer inside an absolute index range.
    fn iter_from(&self, index: usize, start: usize, end: usize) -> impl Iterator<Item = &T> {
        let buffer = &self.buffers[index];

        let len = buffer.items.len();

        let start_index = start.saturating_sub(buffer.start_count).min(len);

        let end_index = end
            .saturating_sub(buffer.start_count)
            .clamp(start_index, len);

        buffer.items[start_index..end_index].iter()
    }

    /// Iterates over all retained messages, oldest first, without consuming them.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.iter_from_range(0, self.message_count)
    }

    /// Iterates over retained messages within an absolute index range.
    ///
    /// Indices count all messages ever written to the queue. The range is
    /// half-open (`start..end`). Messages that are no longer retained are skipped.
    pub fn iter_from_range(&self, start: usize, end: usize) -> impl Iterator<Item = &T> {
        let current = self.current;
        let previous = 1 - current;
        self.iter_from(previous, start, end)
            .chain(self.iter_from(current, start, end))
    }

    /// Removes and returns all retained messages, oldest first.
    ///
    /// Drained messages are no longer available to message readers.
    pub fn drain(&mut self) -> impl Iterator<Item = T> + '_ {
        let previous = 1 - self.current;
        let current = self.current;
        let message_count = self.message_count;

        // Reset the index of both buffers so subsequent writes remain aligned.
        self.buffers[previous].start_count = message_count;
        self.buffers[current].start_count = message_count;

        let (a, b) = self.buffers.split_at_mut(1);

        let (previous_items, current_items) = if previous == 0 {
            (&mut a[0].items, &mut b[0].items)
        } else {
            (&mut b[0].items, &mut a[0].items)
        };

        previous_items.drain(..).chain(current_items.drain(..))
    }

    /// Removes all retained messages.
    pub fn clear(&mut self) {
        for buffer in &mut self.buffers {
            buffer.clear(self.message_count);
        }
    }
}

/// Legacy name of [`Messages`], retained for compatibility.
pub type Events<T> = Messages<T>;

/// Reads the messages that a system has not seen yet.
///
/// Obtained from [`SystemContext::message_reader`](crate::SystemContext::message_reader).
/// The read position is stored per system and message type, so readers in different
/// systems are independent.
#[derive(Debug)]
pub struct MessageReader<'a, T> {
    messages: &'a Messages<T>,
    cursor: &'a mut usize,
}

impl<'a, T> MessageReader<'a, T> {
    pub(crate) fn from_state(messages: &'a Messages<T>, cursor: &'a mut usize) -> Self {
        Self { messages, cursor }
    }

    /// Returns the messages written since this system last read them, oldest first.
    ///
    /// All of them count as read, even if the iterator is dropped early.
    pub fn read(&mut self) -> impl Iterator<Item = &'a T> {
        let start = *self.cursor;
        let end = self.messages.message_count;
        *self.cursor = end;
        self.messages.iter_from_range(start, end)
    }
}

/// Writes messages of one type.
///
/// Obtained from [`SystemContext::message_writer`](crate::SystemContext::message_writer).
pub struct MessageWriter<'a, T> {
    messages: &'a mut Messages<T>,
}

impl<'a, T> MessageWriter<'a, T> {
    /// Creates a writer over a message queue.
    pub fn new(messages: &'a mut Messages<T>) -> Self {
        Self { messages }
    }

    /// Writes one message.
    pub fn write(&mut self, message: T) {
        self.messages.write(message);
    }
}
