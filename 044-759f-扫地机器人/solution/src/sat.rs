use rustsat::{
    solvers::{Solve, SolveIncremental, SolverResult},
    types::{Clause, Lit, TernaryVal},
};

#[derive(Clone, Copy, Debug)]
pub enum Backend {
    Minisat,
    Batsat,
    Cadical,
}

enum Engine {
    Minisat(rustsat_minisat::core::Minisat),
    Batsat(Box<rustsat_batsat::BasicSolver>),
    Cadical(Box<rustsat_cadical::CaDiCaL<'static, 'static>>),
}

pub struct Sat {
    engine: Engine,
    variables: i32,
}

fn literal(value: i32) -> Lit {
    Lit::from_ipasir(value).expect("model literals use nonzero DIMACS IDs")
}

impl Sat {
    pub fn new(backend: Backend) -> Self {
        let engine = match backend {
            Backend::Minisat => Engine::Minisat(Default::default()),
            Backend::Batsat => Engine::Batsat(Default::default()),
            Backend::Cadical => Engine::Cadical(Default::default()),
        };
        Self {
            engine,
            variables: 0,
        }
    }

    pub fn var(&mut self) -> i32 {
        self.variables = self
            .variables
            .checked_add(1)
            .expect("too many SAT variables");
        self.variables
    }

    pub fn add(&mut self, literals: &[i32]) {
        let clause = literals.iter().copied().map(literal).collect::<Clause>();
        match &mut self.engine {
            Engine::Minisat(s) => s.add_clause(clause),
            Engine::Batsat(s) => s.add_clause(clause),
            Engine::Cadical(s) => s.add_clause(clause),
        }
        .expect("failed to add SAT clause");
    }

    // Small local choices use binary clauses. Longer lists use a linear prefix encoding.
    pub fn at_most_one(&mut self, lits: &[i32]) {
        if lits.len() <= 5 {
            for (i, &a) in lits.iter().enumerate() {
                for &b in &lits[..i] {
                    self.add(&[-a, -b]);
                }
            }
        } else {
            let mut seen = lits[0];
            for (i, &lit) in lits[1..].iter().enumerate() {
                self.add(&[-seen, -lit]);
                if i + 2 < lits.len() {
                    let next = self.var();
                    self.add(&[-seen, next]);
                    self.add(&[-lit, next]);
                    seen = next;
                }
            }
        }
    }

    pub fn solve(&mut self, assumptions: &[i32]) -> Result<bool, String> {
        let assumptions: Vec<_> = assumptions.iter().copied().map(literal).collect();
        let answer = match &mut self.engine {
            Engine::Minisat(s) => s.solve_assumps(&assumptions),
            Engine::Batsat(s) => s.solve_assumps(&assumptions),
            Engine::Cadical(s) => s.solve_assumps(&assumptions),
        }
        .map_err(|e| e.to_string())?;
        match answer {
            SolverResult::Sat => Ok(true),
            SolverResult::Unsat => Ok(false),
            SolverResult::Interrupted => Err("SAT solver interrupted".into()),
        }
    }

    pub fn variable_value(&self, positive: i32) -> TernaryVal {
        // Query the variable directly: the MiniSat C interface ignores literal polarity.
        debug_assert!(positive > 0);
        let lit = literal(positive);
        let result = match &self.engine {
            Engine::Minisat(s) => s.lit_val(lit),
            Engine::Batsat(s) => s.lit_val(lit),
            Engine::Cadical(s) => s.lit_val(lit),
        };
        result.expect("model queried after SAT")
    }

    pub fn value(&self, value: i32) -> bool {
        match self.variable_value(value.abs()) {
            TernaryVal::True => value > 0,
            TernaryVal::False => value < 0,
            TernaryVal::DontCare => false,
        }
    }
}
