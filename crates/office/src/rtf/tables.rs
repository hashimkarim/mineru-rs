//! The tables of an RTF file while they are read.

use super::parser::Block;
use crate::{Result, wrong};

/// How many cells a table may have.
const MOST_CELLS: usize = 100_000;

/// What a row says about a cell before its text.
#[derive(Clone, Copy, Default)]
struct Definition {
    /// It belongs to the cell before it or above it.
    joins_left: bool,
    joins_above: bool,
    right: Option<i32>,
}

#[derive(Default)]
pub struct Cell {
    pub blocks: Vec<Block>,
    pub joins_left: bool,
    pub joins_above: bool,
    /// The place of its right side.
    pub right: Option<i32>,
}

impl Cell {
    fn define(&mut self, definition: Definition) {
        Definition { joins_left: self.joins_left, joins_above: self.joins_above, right: self.right } = definition;
    }
}

pub struct Row {
    pub cells: Vec<Cell>,
    pub is_header: bool,
}

pub struct Table {
    pub rows: Vec<Row>,
}

#[derive(Default)]
pub struct Builder {
    rows: Vec<Row>,
    definitions: Vec<Definition>,
    cells: Vec<Cell>,
    /// What is in the next cell so far.
    blocks: Vec<Block>,
    is_header: bool,
    /// What applies to the next definition.
    next: Definition,
    is_open: bool,
    count: usize,
}

impl Builder {
    fn check(&self, cells: usize) -> Result<()> {
        if self.count + cells > MOST_CELLS { wrong("a table has too many cells") } else { Ok(()) }
    }

    pub fn start_row(&mut self) -> Result<()> {
        if self.is_open {
            if !self.cells.is_empty() || !self.blocks.is_empty() {
                self.definitions.clear();
                return Ok(());
            }
            self.end_row()?;
        }
        self.definitions.clear();
        self.is_header = false;
        self.next = Definition::default();
        self.is_open = true;
        Ok(())
    }

    fn open(&mut self) -> Result<()> {
        if self.is_open { Ok(()) } else { self.start_row() }
    }

    pub fn set_header(&mut self) {
        self.is_header = true;
    }

    pub fn join_left(&mut self, joins: bool) {
        self.next.joins_left = joins;
    }

    pub fn join_above(&mut self, joins: bool) {
        self.next.joins_above = joins;
    }

    pub fn define(&mut self, right: Option<i32>) -> Result<()> {
        self.open()?;
        self.check(self.cells.len().max(self.definitions.len() + 1))?;
        let definition = Definition { right, ..std::mem::take(&mut self.next) };
        if let Some(cell) = self.cells.get_mut(self.definitions.len()) {
            cell.define(definition);
        }
        self.definitions.push(definition);
        Ok(())
    }

    pub fn add(&mut self, block: Block) -> Result<()> {
        self.open()?;
        self.blocks.push(block);
        Ok(())
    }

    pub fn end_cell(&mut self) -> Result<()> {
        self.open()?;
        self.check(self.definitions.len().max(self.cells.len() + 1))?;
        let mut cell = Cell { blocks: std::mem::take(&mut self.blocks), ..Cell::default() };
        cell.define(self.definitions.get(self.cells.len()).copied().unwrap_or_default());
        self.cells.push(cell);
        Ok(())
    }

    pub fn end_row(&mut self) -> Result<()> {
        if !self.is_open {
            return Ok(());
        }
        if !self.blocks.is_empty() {
            self.end_cell()?;
        }
        let count = self.definitions.len().max(self.cells.len());
        self.check(count)?;
        while self.cells.len() < count {
            self.end_cell()?;
        }
        if count > 0 {
            self.rows.push(Row { cells: std::mem::take(&mut self.cells), is_header: self.is_header });
            self.count += count;
        }
        self.definitions.clear();
        self.is_open = false;
        Ok(())
    }

    pub fn finish(mut self) -> Result<Option<Table>> {
        self.end_row()?;
        Ok((!self.rows.is_empty()).then_some(Table { rows: self.rows }))
    }
}
