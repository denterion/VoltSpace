//! Transactional edit boundary for non-graphical clients and the desktop.
pub mod extensions;
pub mod scene;
use std::collections::VecDeque;
use voltspace_circuit::{Component, ElectricalNode, Wire};
use voltspace_core::{Error, Id, Result};
use voltspace_project::Project;

#[derive(Clone, Debug)]
pub enum Command {
    SetValue(Id, f64),
    Move(Id, [f32; 3]),
    MovePair([(Id, [f32; 3]); 2]),
    SetTolerance(f64),
    AddNode(ElectricalNode, [f32; 3]),
    Insert(Component),
    Connect(Wire),
    Remove(Id),
    Replace(Project),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Edited,
    Undone,
    Redone,
}

pub struct Session {
    project: Project,
    undo: VecDeque<Project>,
    redo: Vec<Project>,
}

impl Session {
    pub fn new(project: Project) -> Result<Self> {
        project.validate()?;
        Ok(Self {
            project,
            undo: VecDeque::new(),
            redo: Vec::new(),
        })
    }
    pub fn project(&self) -> &Project {
        &self.project
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn execute(&mut self, cmd: Command) -> Result<Event> {
        let mut next = self.project.clone();
        let missing = Error::Invalid("unknown object");
        match cmd {
            Command::Replace(p) => next = p,
            Command::SetValue(id, v) => {
                next.circuit
                    .components
                    .iter_mut()
                    .find(|c| c.id == id)
                    .ok_or(missing)?
                    .parameter
                    .value_si = v
            }
            Command::Move(id, p) => *next.layout.positions.get_mut(&id).ok_or(missing)? = p,
            Command::MovePair(positions) => {
                for (id, pos) in positions {
                    *next
                        .layout
                        .positions
                        .get_mut(&id)
                        .ok_or(Error::Invalid("unknown node"))? = pos;
                }
            }
            Command::SetTolerance(tolerance) => next.simulation.relative_tolerance = tolerance,
            Command::AddNode(n, p) => {
                next.layout.positions.insert(n.id, p);
                next.circuit.nodes.push(n);
            }
            Command::Insert(c) => next.circuit.components.push(c),
            Command::Connect(w) => next.circuit.wires.push(w),
            Command::Remove(id) => {
                if next.layout.positions.remove(&id).is_some() {
                    next.circuit.nodes.retain(|n| n.id != id);
                    next.layout.pins.retain(|n| *n != id);
                } else if next.circuit.components.iter().any(|c| c.id == id)
                    || next.circuit.wires.iter().any(|w| w.id == id)
                {
                    scene::remove(&mut next, &[id]);
                } else {
                    return Err(missing);
                }
            }
        }
        if next.version == 1 && next.needs_v2() {
            next.version = 2;
        }
        if matches!(next.version, 1 | 2) && next.needs_v3() {
            next.version = 3;
        }
        next.sync_sheet();
        next.validate()?;
        if self.undo.len() == 64 {
            self.undo.pop_front();
        }
        self.undo
            .push_back(std::mem::replace(&mut self.project, next));
        self.redo.clear();
        tracing::info!("Edit committed");
        Ok(Event::Edited)
    }
    pub fn undo(&mut self) -> Option<Event> {
        self.redo
            .push(std::mem::replace(&mut self.project, self.undo.pop_back()?));
        tracing::info!("Undo");
        Some(Event::Undone)
    }
    pub fn redo(&mut self) -> Option<Event> {
        self.undo
            .push_back(std::mem::replace(&mut self.project, self.redo.pop()?));
        tracing::info!("Redo");
        Some(Event::Redone)
    }
}
