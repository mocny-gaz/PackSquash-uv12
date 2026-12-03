use std::collections::{HashMap, HashSet};

use glsl_lang::ast::{
	ArrayedIdentifier, Condition, ConditionData, Expr, ExprData, ExternalDeclarationData, Identifier,
	SingleDeclaration, StructSpecifier, TranslationUnit, TypeName
};
use glsl_lang::visitor::{Host, HostMut, Visit, Visitor, VisitorMut};

struct IdentifierCollector<'a>(&'a mut HashSet<String>);

impl Visitor for IdentifierCollector<'_> {
	fn visit_identifier(&mut self, identifier: &Identifier) -> Visit {
		self.0.insert(identifier.0.to_string());
		Visit::Children
	}

	fn visit_type_name(&mut self, type_name: &TypeName) -> Visit {
		self.0.insert(type_name.0.to_string());
		Visit::Children
	}
}

#[derive(Default)]
struct LocalsAnalyzer {
	declared: HashSet<String>,
	uses: HashMap<String, usize>,
	unrenamable: bool
}

impl LocalsAnalyzer {
	fn declare(&mut self, identifier: &Identifier) {
		let name = identifier.0.to_string();

		*self.uses.entry(name.clone()).or_default() += 1;
		self.declared.insert(name);
	}
}

impl Visitor for LocalsAnalyzer {
	fn visit_arrayed_identifier(&mut self, identifier: &ArrayedIdentifier) -> Visit {
		self.declare(&identifier.ident);
		Visit::Children
	}

	fn visit_single_declaration(&mut self, declaration: &SingleDeclaration) -> Visit {
		if let Some(name) = &declaration.name {
			self.declare(name);
		}

		Visit::Children
	}

	fn visit_expr(&mut self, expr: &Expr) -> Visit {
		if let ExprData::Variable(identifier) = &expr.content {
			*self.uses.entry(identifier.0.to_string()).or_default() += 1;
		}

		Visit::Children
	}

	fn visit_struct_specifier(&mut self, _: &StructSpecifier) -> Visit {
		self.unrenamable = true;
		Visit::Parent
	}

	fn visit_condition(&mut self, condition: &Condition) -> Visit {
		self.unrenamable |= matches!(condition.content, ConditionData::Assignment(..));
		Visit::Children
	}
}

struct Renamer<'a>(&'a HashMap<String, String>);

impl Renamer<'_> {
	fn rename(&self, identifier: &mut Identifier) {
		if let Some(new_name) = self.0.get(identifier.0.as_str()) {
			identifier.content.0 = new_name.as_str().into();
		}
	}
}

impl VisitorMut for Renamer<'_> {
	fn visit_single_declaration(&mut self, declaration: &mut SingleDeclaration) -> Visit {
		if let Some(name) = &mut declaration.name {
			self.rename(name);
		}

		Visit::Children
	}

	fn visit_arrayed_identifier(&mut self, identifier: &mut ArrayedIdentifier) -> Visit {
		self.rename(&mut identifier.ident);
		Visit::Children
	}

	fn visit_expr(&mut self, expr: &mut Expr) -> Visit {
		if let ExprData::Variable(identifier) = &mut expr.content {
			self.rename(identifier);
		}

		Visit::Children
	}
}

fn short_names() -> impl Iterator<Item = String> {
	const FIRST: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
	const NEXT: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

	FIRST.chars().map(String::from).chain(
		FIRST
			.chars()
			.flat_map(|first| NEXT.chars().map(move |next| format!("{first}{next}")))
	)
}

pub fn rename_local_variables(translation_unit: &mut TranslationUnit) {
	let mut all_names = HashSet::new();
	let mut global_names = HashSet::new();

	translation_unit.visit(&mut IdentifierCollector(&mut all_names));

	for declaration in &translation_unit.0 {
		if let ExternalDeclarationData::FunctionDefinition(definition) = &declaration.content {
			global_names.insert(definition.prototype.name.0.to_string());
		} else {
			declaration.visit(&mut IdentifierCollector(&mut global_names));
		}
	}

	for declaration in &mut translation_unit.0 {
		let ExternalDeclarationData::FunctionDefinition(definition) = &mut declaration.content else {
			continue;
		};

		let mut analyzer = LocalsAnalyzer::default();
		definition.visit(&mut analyzer);

		if analyzer.unrenamable {
			continue;
		}

		let mut old_names: Vec<_> = analyzer
			.declared
			.into_iter()
			.filter(|name| name.len() > 1 && !global_names.contains(name))
			.collect();
		old_names.sort_by(|a, b| {
			analyzer.uses[b]
				.cmp(&analyzer.uses[a])
				.then_with(|| a.cmp(b))
		});

		let mut new_names = short_names()
			.filter(|name| !all_names.contains(name) && !matches!(name.as_str(), "if" | "do" | "in"));
		let renames: HashMap<_, _> = old_names
			.into_iter()
			.zip(new_names.by_ref())
			.filter(|(old_name, new_name)| new_name.len() < old_name.len())
			.collect();

		definition.visit_mut(&mut Renamer(&renames));
	}
}
