//! One canonical native task array, shared across current field and battle owners.
//! Lifted from the existing independently original-C-tested field task pool.
//! Game owns this pool. Never move it out during callbacks or copy whole task
//! records back after dispatch: callbacks can mutate links/functions/slot0 data.
pub(crate) const CAPACITY:usize=16;
pub(crate) const HEAD:u8=0xfe;
pub(crate) const TAIL:u8=0xff;
#[derive(Clone, Copy, Debug)]
pub(crate) struct Task<F> {
    pub(crate) function: F,
    pub(crate) active: bool,
    pub(crate) prev: u8,
    pub(crate) next: u8,
    pub(crate) priority: u8,
    pub(crate) data: [i16; 16],
}

#[derive(Debug)]
pub(crate) struct TaskPool<F> {
    pub(crate) slots: [Task<F>; CAPACITY],
}

impl<F: Copy + Default> Default for TaskPool<F> {
    fn default() -> Self {
        let mut pool = Self {
            slots: [Task {
                function: F::default(),
                active: false,
                prev: 0,
                next: 0,
                priority: 0xff,
                data: [0; 16],
            }; CAPACITY],
        };
        pool.reset();
        pool
    }
}

impl<F: Copy + Default> TaskPool<F> {
    pub(crate) fn reset(&mut self) {
        for (i, slot) in self.slots.iter_mut().enumerate() {
            *slot = Task {
                function: F::default(),
                active: false,
                prev: i as u8,
                next: (i + 1) as u8,
                priority: 0xff,
                data: [0; 16],
            };
        }
        self.slots[0].prev = HEAD;
        self.slots[CAPACITY - 1].next = TAIL;
    }

    pub(crate) fn first_active(&self) -> u8 {
        self.slots
            .iter()
            .position(|task| task.active && task.prev == HEAD)
            .unwrap_or(CAPACITY) as u8
    }

    pub(crate) fn create(&mut self, function: F, priority: u8) -> u8 {
        let Some(index) = self.slots.iter().position(|task| !task.active) else {
            // Native CreateTask returns zero even though slot zero is occupied.
            return 0;
        };
        self.slots[index].function = function;
        self.slots[index].priority = priority;
        self.insert(index as u8);
        self.slots[index].data = [0; 16];
        self.slots[index].active = true;
        index as u8
    }

    pub(crate) fn insert(&mut self, index: u8) {
        let new = index as usize;
        let mut cursor = self.first_active();
        if cursor as usize == CAPACITY {
            self.slots[new].prev = HEAD;
            self.slots[new].next = TAIL;
            return;
        }
        loop {
            let current = cursor as usize;
            if self.slots[new].priority < self.slots[current].priority {
                let previous = self.slots[current].prev;
                self.slots[new].prev = previous;
                self.slots[new].next = cursor;
                if previous != HEAD {
                    self.slots[previous as usize].next = index;
                }
                self.slots[current].prev = index;
                return;
            }
            if self.slots[current].next == TAIL {
                self.slots[new].prev = cursor;
                self.slots[new].next = TAIL;
                self.slots[current].next = index;
                return;
            }
            cursor = self.slots[current].next;
        }
    }

    pub(crate) fn destroy(&mut self, id: u8) {
        let task = self.slots[id as usize];
        if !task.active {
            return;
        }
        self.slots[id as usize].active = false;
        if task.prev == HEAD {
            if task.next != TAIL {
                self.slots[task.next as usize].prev = HEAD;
            }
        } else if task.next == TAIL {
            self.slots[task.prev as usize].next = TAIL;
        } else {
            self.slots[task.prev as usize].next = task.next;
            self.slots[task.next as usize].prev = task.prev;
        }
        // Native DestroyTask preserves this slot's function, links and data.
        // RunTasks reads its next link AFTER invoking the callback.
    }

    pub(crate) fn run(&mut self, mut callback: impl FnMut(&mut Self, u8)) {
        let mut cursor = self.first_active();
        if cursor as usize == CAPACITY {
            return;
        }
        loop {
            callback(self, cursor);
            cursor = self.slots[cursor as usize].next;
            if cursor == TAIL {
                return;
            }
        }
    }

}
