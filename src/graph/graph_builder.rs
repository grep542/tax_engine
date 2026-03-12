use crate::entities::canonical::{ExpenseClass, NormalizedDataset};
use petgraph::graph::{DiGraph, NodeIndex};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Node {
    Company {
        name: String,
        industry: Option<String>,
    },
    Employee {
        id: String,
        name: String,
        role: String,
        department: String,
        wages: f64,
    },
    Department {
        name: String,
    },
    Project {
        name: String,
    },
    Expense {
        category: String,
        amount: f64,
        class: ExpenseClass,
    },
}

#[derive(Debug, Clone)]
pub enum Edge {
    Employs,
    BelongsTo,
    WorksOn,
    HasExpense,
}

pub struct TaxGraph {
    pub graph: DiGraph<Node, Edge>,
    pub company_node: NodeIndex,
    pub dept_nodes: HashMap<String, NodeIndex>,
    pub project_nodes: HashMap<String, NodeIndex>,
}

impl TaxGraph {
    pub fn build(company_name: &str, industry: Option<&str>, dataset: &NormalizedDataset) -> Self {
        let mut graph = DiGraph::new();
        let company_node = graph.add_node(Node::Company {
            name: company_name.to_string(),
            industry: industry.map(ToString::to_string),
        });

        let mut dept_nodes = HashMap::new();
        let mut project_nodes = HashMap::new();

        for record in &dataset.payroll_records {
            if !record.department.is_empty() && !dept_nodes.contains_key(&record.department) {
                let department_node = graph.add_node(Node::Department {
                    name: record.department.clone(),
                });
                dept_nodes.insert(record.department.clone(), department_node);
            }
        }

        for record in &dataset.payroll_records {
            let employee_node = graph.add_node(Node::Employee {
                id: record.employee_id.clone(),
                name: record.employee_name.clone(),
                role: record.role.clone(),
                department: record.department.clone(),
                wages: record.wages,
            });

            graph.add_edge(company_node, employee_node, Edge::Employs);

            if let Some(department_node) = dept_nodes.get(&record.department).copied() {
                graph.add_edge(employee_node, department_node, Edge::BelongsTo);
            }

            if let Some(project_name) = record.project.as_ref().filter(|name| !name.is_empty()) {
                let project_node =
                    *project_nodes
                        .entry(project_name.clone())
                        .or_insert_with(|| {
                            graph.add_node(Node::Project {
                                name: project_name.clone(),
                            })
                        });
                graph.add_edge(employee_node, project_node, Edge::WorksOn);
            }
        }

        for expense in &dataset.expenses {
            let expense_node = graph.add_node(Node::Expense {
                category: expense.category.clone(),
                amount: expense.amount,
                class: ExpenseClass::from_str(&expense.category),
            });

            if let Some(project_name) = expense.project.as_ref().filter(|name| !name.is_empty()) {
                let project_node =
                    *project_nodes
                        .entry(project_name.clone())
                        .or_insert_with(|| {
                            graph.add_node(Node::Project {
                                name: project_name.clone(),
                            })
                        });
                graph.add_edge(project_node, expense_node, Edge::HasExpense);
            } else {
                graph.add_edge(company_node, expense_node, Edge::HasExpense);
            }
        }

        Self {
            graph,
            company_node,
            dept_nodes,
            project_nodes,
        }
    }
}
