// -------------------- Default SQL Dialect --------------------

macro_rules! impl_default_sql_dialect {
    ($dialect:ty, kind: $kind:expr, dialect: $dialect_overrides:block, visitor: $visitor_overrides:block) => {
        redundancy::reimpl! {
            template DefaultVisitor {
                // ----- Identifiers and references
                fn visit_identifier(&mut self, node: &IdentifierNode) -> VisitControl {
                    if node.name.is_empty() { self.set_error("empty or invalid identifier"); }
                    self.append(self.left_identifier_wrapper());
                    self.append_identifier(&node.name);
                    self.append(self.right_identifier_wrapper());

                    VisitControl::SkipChildren
                }

                fn visit_schemable_identifier(&mut self, node: &SchemableIdentifierNode) -> VisitControl {
                    if let Some(schema) = &node.schema {
                        self.emit(schema);
                        self.append(".");
                    }
                    self.emit(&node.identifier);

                    VisitControl::SkipChildren
                }

                fn visit_raw(&mut self, node: &RawNode) -> VisitControl {
                    for (i, fragment) in node.sql_fragments.iter().enumerate() {
                        self.append(fragment);

                        if let Some(parameter) = node.parameters.get(i) {
                            self.emit_op(parameter);
                        }
                    }

                    VisitControl::SkipChildren
                }

                fn visit_reference(&mut self, node: &ReferenceNode) -> VisitControl {
                    if let Some(table) = &node.table {
                        self.emit(table);
                        self.append(".");
                    }
                    match &node.column {
                        ReferenceColumnNode::Column(column) => self.emit(column),
                        ReferenceColumnNode::SelectAll(_) => self.append("*"),
                    }
                    VisitControl::SkipChildren
                }

                fn visit_column(&mut self, node: &ColumnNode) -> VisitControl {
                    if node.column.name.is_empty() { self.set_error("expected a plain, unqualified column name"); }
                    self.emit(&node.column);
                    VisitControl::SkipChildren
                }

                fn visit_table(&mut self, node: &TableNode) -> VisitControl {
                    self.emit(&node.table);
                    VisitControl::SkipChildren
                }

                fn visit_alias(&mut self, node: &AliasNode) -> VisitControl {
                    self.emit_op(&node.node);
                    self.append(" AS ");
                    self.emit_op(&node.alias);
                    VisitControl::SkipChildren
                }

                fn visit_select_all(&mut self, _node: &SelectAllNode) -> VisitControl {
                    self.append("*");
                    VisitControl::SkipChildren
                }

                // ----- Values

                fn visit_value(&mut self, node: &ValueNode) -> VisitControl {
                    if node.immediate == Some(true) || self.inline_depth > 0 {
                        self.append_literal(&node.value);
                    } else {
                        self.bind_value(&node.value);
                    }
                    VisitControl::SkipChildren
                }

                fn visit_value_list(&mut self, node: &ValueListNode) -> VisitControl {
                    self.append("(");
                    self.emit_list(&node.values);
                    self.append(")");
                    VisitControl::SkipChildren
                }

                fn visit_primitive_value_list(&mut self, node: &PrimitiveValueListNode) -> VisitControl {
                    self.append("(");
                    for (i, value) in node.values.iter().enumerate() {
                        if i > 0 {
                            self.append(", ");
                        }
                        if self.inline_depth > 0 {
                            self.append_literal(value);
                        } else {
                            self.bind_value(value);
                        }
                    }
                    self.append(")");
                    VisitControl::SkipChildren
                }

                fn visit_list(&mut self, node: &ListNode) -> VisitControl {
                    self.emit_list(&node.items); VisitControl::SkipChildren
                }

                fn visit_default_insert_value(&mut self, _node: &DefaultInsertValueNode) -> VisitControl {
                    let value = self.default_insert_value();
                    self.append(value);
                    VisitControl::SkipChildren
                }

                fn visit_default_value(&mut self, node: &DefaultValueNode) -> VisitControl {
                    self.append("DEFAULT ");
                    let wrap = self.wraps_default_expressions()
                        && !matches!(&*node.default_value, OperationNode::ValueNode(_) | OperationNode::ParensNode(_));
                    if wrap { self.append("("); }
                    self.inline_depth += 1;
                    self.emit_op(&node.default_value);
                    self.inline_depth -= 1;
                    if wrap { self.append(")"); }
                    VisitControl::SkipChildren
                }

                // ----- Expressions

                fn visit_and(&mut self, node: &AndNode) -> VisitControl {
                    self.emit_op(&node.left);
                    self.append(" AND ");
                    self.emit_op(&node.right);
                    VisitControl::SkipChildren
                }

                fn visit_or(&mut self, node: &OrNode) -> VisitControl {
                    self.emit_op(&node.left);
                    self.append(" OR ");
                    self.emit_op(&node.right);
                    VisitControl::SkipChildren
                }

                fn visit_parens(&mut self, node: &ParensNode) -> VisitControl {
                    self.append("(");
                    self.emit_op(&node.node);
                    self.append(")");
                    VisitControl::SkipChildren
                }

                fn visit_operator(&mut self, node: &OperatorNode) -> VisitControl {
                    self.append_uppercase(node.operator.as_str());
                    VisitControl::SkipChildren
                }

                fn visit_binary_operation(&mut self, node: &BinaryOperationNode) -> VisitControl {
                    self.emit_op(&node.left_operand);
                    self.append(" ");
                    self.emit_op(&node.operator);
                    self.append(" ");
                    self.emit_op(&node.right_operand);
                    VisitControl::SkipChildren
                }

                fn visit_unary_operation(&mut self, node: &UnaryOperationNode) -> VisitControl {
                    self.emit_op(&node.operator);
                    let is_minus = matches!(node.operator.as_ref(), OperationNode::OperatorNode(OperatorNode { operator: Operator::Sub }));
                    if !is_minus { self.append(" "); }
                    self.emit_op(&node.operand); VisitControl::SkipChildren
                }

                fn visit_function(&mut self, node: &FunctionNode) -> VisitControl {
                    self.append(&node.func);
                    self.append("(");
                    self.emit_list(&node.arguments);
                    self.append(")");
                    VisitControl::SkipChildren
                }

                fn visit_aggregate_function(&mut self, node: &AggregateFunctionNode) -> VisitControl {
                    self.append(&node.func); self.append("(");
                    if node.distinct == Some(true) { self.append("DISTINCT "); }
                    self.emit_list(&node.aggregated);
                    if let Some(order) = &node.order_by { self.append(" "); self.emit(order); }
                    self.append(")");
                    if let Some(within) = &node.within_group { self.append(" WITHIN GROUP ("); self.emit(within); self.append(")"); }
                    if let Some(filter) = &node.filter { self.append(" FILTER("); self.emit(filter); self.append(")"); }
                    if let Some(over) = &node.over { self.append(" "); self.emit(over); }
                    VisitControl::SkipChildren
                }

                fn visit_over(&mut self, node: &OverNode) -> VisitControl {
                    self.append("OVER(");
                    if let Some(partition) = &node.partition_by { self.emit(partition); if node.order_by.is_some() { self.append(" "); } }
                    if let Some(order) = &node.order_by { self.emit(order); }
                    if let Some(frame) = node.frame {
                        if node.partition_by.is_some() || node.order_by.is_some() { self.append(" "); }
                        self.append(match frame.units { FrameUnits::Rows => "ROWS", FrameUnits::Range => "RANGE", FrameUnits::Groups => "GROUPS" });
                        let bound = |bound: FrameBound| match bound {
                            FrameBound::UnboundedPreceding => "UNBOUNDED PRECEDING".to_owned(),
                            FrameBound::Preceding(n) => format!("{n} PRECEDING"),
                            FrameBound::CurrentRow => "CURRENT ROW".to_owned(),
                            FrameBound::Following(n) => format!("{n} FOLLOWING"),
                            FrameBound::UnboundedFollowing => "UNBOUNDED FOLLOWING".to_owned(),
                        };
                        self.append(&format!(" BETWEEN {} AND {}", bound(frame.start), bound(frame.end)));
                    }
                    self.append(")"); VisitControl::SkipChildren
                }

                fn visit_partition_by(&mut self, node: &PartitionByNode) -> VisitControl {
                    self.append("PARTITION BY ");
                    self.emit_list(&node.items);
                    VisitControl::SkipChildren
                }

                fn visit_partition_by_item(&mut self, node: &PartitionByItemNode) -> VisitControl {
                    self.emit(&node.partition_by);
                    VisitControl::SkipChildren
                }

                fn visit_case(&mut self, node: &CaseNode) -> VisitControl {
                    self.append("CASE"); if let Some(value) = &node.value { self.append(" "); self.emit_op(value); }
                    if let Some(whens) = &node.when { if !whens.is_empty() { self.append(" "); self.emit_list_with(whens, " "); } }
                    if let Some(otherwise) = &node.else_result { self.append(" ELSE "); self.emit_op(otherwise); }
                    self.append(" END"); if node.is_statement == Some(true) { self.append(" CASE"); }
                    VisitControl::SkipChildren
                }

                fn visit_when(&mut self, node: &WhenNode) -> VisitControl {
                    self.append("WHEN ");
                    self.emit_op(&node.condition);
                    if let Some(result) = &node.result {
                        self.append(" THEN ");
                        self.emit_op(result);
                    }
                    VisitControl::SkipChildren
                }

                fn visit_cast(&mut self, node: &CastNode) -> VisitControl {
                    self.append("CAST(");
                    self.emit_op(&node.expression);
                    self.append(" AS ");
                    self.emit_op(&node.data_type);
                    self.append(")");
                    VisitControl::SkipChildren
                }

                fn visit_collate(&mut self, node: &CollateNode) -> VisitControl {
                    self.append("COLLATE ");
                    self.emit(&node.collation);
                    VisitControl::SkipChildren
                }

                fn visit_tuple(&mut self, node: &TupleNode) -> VisitControl {
                    self.append("(");
                    self.emit_list(&node.values);
                    self.append(")");
                    VisitControl::SkipChildren
                }

                // ----- Statements

                // The current visitor API does not expose parent-node context. Root-query
                // SQL follows the TypeScript compiler ordering; parent-sensitive wrapping
                // of nested query nodes needs a parent-aware walker extension.
                fn visit_select_query(&mut self, node: &SelectQueryNode) -> VisitControl {
                    if let Some(explain) = &node.explain { self.emit(explain); self.append(" "); }
                    if let Some(with) = &node.with { self.emit(with); self.append(" "); }
                    // `INTERSECT` binds tighter than `UNION` and `EXCEPT` outside SQLite,
                    // so the operations before it are grouped to keep call order.
                    let groups = self.intersect_groups(node.set_operations.as_deref().unwrap_or_default());
                    for _ in 0..groups.len() { self.append("("); }
                    self.append("SELECT");
                    if let Some(distinct_on) = &node.distinct_on { if !distinct_on.is_empty() { self.append(" "); self.append("DISTINCT ON ("); self.emit_list(distinct_on); self.append(")"); } }
                    if let Some(modifiers) = &node.front_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
                    if let Some(top) = &node.top { self.append(" "); self.emit(top); }
                    if let Some(selections) = &node.selections {
                        if !selections.is_empty() { self.append(" "); self.emit_list(selections); }
                    }
                    if let Some(from) = &node.from { self.append(" "); self.emit(from); }
                    if let Some(joins) = &node.joins { if !joins.is_empty() { self.append(" "); self.emit_list_with(joins, " "); } }
                    if let Some(filter) = &node.filter { self.append(" "); self.emit(filter); }
                    if let Some(group) = &node.group_by { self.append(" "); self.emit(group); }
                    if let Some(having) = &node.having { self.append(" "); self.emit(having); }
                    if let Some(sets) = &node.set_operations { for (index, set) in sets.iter().enumerate() { if groups.contains(&index) { self.append(")"); } self.append(" "); self.emit(set); } }
                    if let Some(order) = &node.order_by { self.append(" "); self.emit(order); }
                    if let Some(limit) = &node.limit { self.append(" "); self.emit(limit); }
                    if let Some(offset) = &node.offset { self.append(" "); self.emit(offset); }
                    if let Some(fetch) = &node.fetch { self.append(" "); self.emit(fetch); }
                    if let Some(modifiers) = &node.end_modifiers {
                        if !modifiers.is_empty() {
                            let mut sorted: Vec<&SelectModifierNode> = modifiers.iter().collect();
                            sorted.sort_by_key(|item| match item.modifier {
                                Some(SelectModifier::Distinct) => 0,
                                Some(SelectModifier::ForKeyShare | SelectModifier::ForNoKeyUpdate | SelectModifier::ForUpdate | SelectModifier::ForShare) => 1,
                                Some(SelectModifier::NoWait | SelectModifier::SkipLocked) => 2,
                                None => 3,
                            });
                            self.append(" ");
                            for (index, modifier) in sorted.iter().enumerate() {
                                if index > 0 { self.append(" "); }
                                self.emit(*modifier);
                            }
                        }
                    }
                    VisitControl::SkipChildren
                }

                fn visit_insert_query(&mut self, node: &InsertQueryNode) -> VisitControl {
                    if let Some(explain) = &node.explain { self.emit(explain); self.append(" "); }
                    if let Some(with) = &node.with { self.emit(with); self.append(" "); }
                    self.append(if node.replace == Some(true) { "REPLACE" } else { "INSERT" });
                    if let Some(action) = &node.or_action { self.append(" "); self.emit(action); }
                    if let Some(top) = &node.top { self.append(" "); self.emit(top); }
                    if let Some(into) = &node.into { self.append(" INTO "); self.emit(into); }
                    if let Some(columns) = &node.columns { self.append(" ("); self.emit_list(columns); self.append(")"); }
                    if let Some(output) = &node.output { self.append(" "); self.emit(output); }
                    if let Some(values) = &node.values { self.append(" "); self.emit_op(values); }
                    if node.default_values == Some(true) { self.append(" DEFAULT VALUES"); }
                    if let Some(conflict) = &node.on_conflict { self.append(" "); self.emit(conflict); }
                    if let Some(duplicate) = &node.on_duplicate_key { self.append(" "); self.emit(duplicate); }
                    if let Some(returning) = &node.returning { self.append(" "); self.emit(returning); }
                    if let Some(modifiers) = &node.end_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
                    VisitControl::SkipChildren
                }

                fn visit_update_query(&mut self, node: &UpdateQueryNode) -> VisitControl {
                    if let Some(explain) = &node.explain { self.emit(explain); self.append(" "); }
                    if let Some(with) = &node.with { self.emit(with); self.append(" "); }
                    self.append("UPDATE ");
                    if let Some(top) = &node.top { self.emit(top); self.append(" "); }
                    if let Some(table) = &node.table { self.emit_op(table); self.append(" "); }
                    self.append("SET ");
                    if let Some(updates) = &node.updates { self.emit_list(updates); }
                    if let Some(output) = &node.output { self.append(" "); self.emit(output); }
                    if let Some(from) = &node.from { self.append(" "); self.emit(from); }
                    if let Some(joins) = &node.joins { if node.from.is_none() { self.set_error("joins in an update query require a FROM clause in the default compiler"); } else { self.append(" "); self.emit_list_with(joins, " "); } }
                    if let Some(filter) = &node.filter { self.append(" "); self.emit(filter); }
                    if let Some(returning) = &node.returning { self.append(" "); self.emit(returning); }
                    if let Some(order) = &node.order_by { self.append(" "); self.emit(order); }
                    if let Some(limit) = &node.limit { self.append(" "); self.emit(limit); }
                    if let Some(modifiers) = &node.end_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
                    VisitControl::SkipChildren
                }

                fn visit_delete_query(&mut self, node: &DeleteQueryNode) -> VisitControl {
                    if let Some(explain) = &node.explain { self.emit(explain); self.append(" "); }
                    if let Some(with) = &node.with { self.emit(with); self.append(" "); }
                    self.append("DELETE ");
                    if let Some(top) = &node.top { self.emit(top); self.append(" "); }
                    self.emit(&node.from);
                    if let Some(output) = &node.output { self.append(" "); self.emit(output); }
                    if let Some(using) = &node.using { self.append(" "); self.emit(using); }
                    if let Some(joins) = &node.joins { if node.using.is_none() { self.set_error("joins in a delete query require a USING clause"); } else { self.append(" "); self.emit_list_with(joins, " "); } }
                    if let Some(filter) = &node.filter { self.append(" "); self.emit(filter); }
                    if let Some(returning) = &node.returning { self.append(" "); self.emit(returning); }
                    if let Some(order) = &node.order_by { self.append(" "); self.emit(order); }
                    if let Some(limit) = &node.limit { self.append(" "); self.emit(limit); }
                    if let Some(modifiers) = &node.end_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
                    VisitControl::SkipChildren
                }

                fn visit_merge_query(&mut self, node: &MergeQueryNode) -> VisitControl {
                    if let Some(explain) = &node.explain { self.emit(explain); self.append(" "); }
                    if let Some(with) = &node.with { self.emit(with); self.append(" "); }
                    self.append("MERGE ");
                    if let Some(top) = &node.top { self.emit(top); self.append(" "); }
                    self.append("INTO ");
                    self.emit(&node.into);
                    if let Some(using) = &node.using { self.append(" "); self.emit(using); }
                    if let Some(whens) = &node.whens { for when in whens { self.append(" "); self.emit(when); } }
                    if let Some(returning) = &node.returning { self.append(" "); self.emit(returning); }
                    if let Some(output) = &node.output { self.append(" "); self.emit(output); }
                    if let Some(modifiers) = &node.end_modifiers { for modifier in modifiers { self.append(" "); self.emit_op(modifier); } }
                    VisitControl::SkipChildren
                }

                // ----- Query clauses

                fn visit_selection(&mut self, node: &SelectionNode) -> VisitControl {
                    self.emit(&node.selection);
                    VisitControl::SkipChildren
                }

                fn visit_from(&mut self, node: &FromNode) -> VisitControl {
                    self.append("FROM ");
                    self.emit_list(&node.froms);
                    VisitControl::SkipChildren
                }

                fn visit_join(&mut self, node: &JoinNode) -> VisitControl {
                    self.append(match node.join_type {
                        JoinType::InnerJoin => "INNER JOIN ", JoinType::LeftJoin => "LEFT JOIN ",
                        JoinType::RightJoin => "RIGHT JOIN ", JoinType::FullJoin => "FULL JOIN ",
                        JoinType::CrossJoin => "CROSS JOIN ", JoinType::LateralInnerJoin => "INNER JOIN LATERAL ",
                        JoinType::LateralLeftJoin => "LEFT JOIN LATERAL ", JoinType::LateralCrossJoin => "CROSS JOIN LATERAL ",
                        JoinType::Using => "USING ", JoinType::OuterApply => "OUTER APPLY ", JoinType::CrossApply => "CROSS APPLY ",
                    });
                    self.emit_op(&node.table);
                    if let Some(on) = &node.on { self.append(" "); self.emit(on); }
                    VisitControl::SkipChildren
                }

                fn visit_on(&mut self, node: &OnNode) -> VisitControl {
                    self.append("ON ");
                    self.emit_op(&node.on);
                    VisitControl::SkipChildren
                }

                fn visit_using(&mut self, node: &UsingNode) -> VisitControl {
                    self.append("USING ");
                    self.emit_list(&node.tables);
                    VisitControl::SkipChildren
                }

                fn visit_where(&mut self, node: &WhereNode) -> VisitControl {
                    self.append("WHERE ");
                    self.emit_op(&node.filter);
                    VisitControl::SkipChildren
                }

                fn visit_having(&mut self, node: &HavingNode) -> VisitControl {
                    self.append("HAVING ");
                    self.emit_op(&node.having);
                    VisitControl::SkipChildren
                }

                fn visit_group_by(&mut self, node: &GroupByNode) -> VisitControl {
                    self.append("GROUP BY ");
                    self.emit_list(&node.items);
                    VisitControl::SkipChildren
                }

                fn visit_group_by_item(&mut self, node: &GroupByItemNode) -> VisitControl {
                    self.emit_op(&node.group_by);
                    VisitControl::SkipChildren
                }

                fn visit_order_by(&mut self, node: &OrderByNode) -> VisitControl {
                    self.append("ORDER BY ");
                    self.emit_list(&node.items);
                    VisitControl::SkipChildren
                }

                fn visit_order_by_item(&mut self, node: &OrderByItemNode) -> VisitControl {
                    self.emit_op(&node.order_by);
                    if let Some(direction) = &node.direction { self.append(" "); self.emit_op(direction); }
                    if let Some(collation) = &node.collation { self.append(" "); self.emit(collation); }
                    if let Some(nulls) = node.nulls { self.append(match nulls { NullsOrder::First => " NULLS FIRST", NullsOrder::Last => " NULLS LAST" }); }
                    VisitControl::SkipChildren
                }

                fn visit_limit(&mut self, node: &LimitNode) -> VisitControl {
                    self.append("LIMIT ");
                    self.emit_op(&node.limit);
                    VisitControl::SkipChildren
                }

                fn visit_offset(&mut self, node: &OffsetNode) -> VisitControl {
                    self.append("OFFSET ");
                    self.emit_op(&node.offset);
                    VisitControl::SkipChildren
                }

                fn visit_fetch(&mut self, node: &FetchNode) -> VisitControl {
                    self.append("FETCH NEXT ");
                    self.emit(&node.row_count);
                    self.append(match node.modifier { FetchModifier::Only => " ROWS ONLY", FetchModifier::WithTies => " ROWS WITH TIES" });
                    VisitControl::SkipChildren
                }

                fn visit_top(&mut self, node: &TopNode) -> VisitControl {
                    self.append("TOP(");
                    match &node.expression { NumericLiteral::Number(value) => self.append(&value.to_string()), NumericLiteral::BigInt(value) => self.append(&value.to_string()) }
                    self.append(")");
                    if let Some(modifier) = node.modifiers {
                        self.append(" ");
                        self.append(match modifier { TopModifier::Percent => "PERCENT", TopModifier::WithTies => "WITH TIES", TopModifier::PercentWithTies => "PERCENT WITH TIES" });
                    }
                    VisitControl::SkipChildren
                }

                fn visit_returning(&mut self, node: &ReturningNode) -> VisitControl {
                    self.append("RETURNING ");
                    self.emit_list(&node.selections);
                    VisitControl::SkipChildren
                }

                fn visit_output(&mut self, node: &OutputNode) -> VisitControl {
                    self.append("OUTPUT ");
                    self.emit_list(&node.selections);
                    VisitControl::SkipChildren
                }

                fn visit_with(&mut self, node: &WithNode) -> VisitControl {
                    self.append("WITH ");
                    if node.recursive == Some(true) {
                        self.append("RECURSIVE ");
                    }
                    for (i, cte) in node.expressions.iter().enumerate() {
                        if i > 0 {
                            self.append(", ");
                        }
                        self.emit(cte);
                    }
                    VisitControl::SkipChildren
                }

                fn visit_common_table_expression(&mut self, node: &CommonTableExpressionNode) -> VisitControl {
                    self.emit(&node.name);
                    self.append(" AS ");
                    if let Some(materialized) = node.materialized {
                        if !materialized { self.append("NOT "); }
                        self.append("MATERIALIZED ");
                    }
                    self.emit_op(&node.expression);
                    VisitControl::SkipChildren
                }

                fn visit_common_table_expression_name(
                    &mut self,
                    node: &CommonTableExpressionNameNode,
                ) -> VisitControl {
                    self.emit(&node.table);
                    if let Some(columns) = &node.columns {
                        self.append("(");
                        self.emit_list(columns);
                        self.append(")");
                    }
                    VisitControl::SkipChildren
                }

                fn visit_values(&mut self, node: &ValuesNode) -> VisitControl {
                    self.append("VALUES ");
                    for (i, item) in node.values.iter().enumerate() {
                        if i > 0 {
                            self.append(", ");
                        }
                        self.emit(item);
                    }
                    VisitControl::SkipChildren
                }

                fn visit_set_operation(&mut self, node: &SetOperationNode) -> VisitControl {
                    self.append(match node.operator {
                        SetOperator::Union => "UNION",
                        SetOperator::Intersect => "INTERSECT",
                        SetOperator::Except => "EXCEPT",
                    });
                    if node.all {
                        self.append(" ALL");
                    }
                    self.append(" ");
                    let compound = matches!(node.expression.as_ref(), OperationNode::SelectQueryNode(query)
                        if query.set_operations.is_some() || query.order_by.is_some() || query.limit.is_some()
                            || query.offset.is_some() || query.fetch.is_some() || query.with.is_some()
                            || query.end_modifiers.is_some() || query.explain.is_some());
                    if compound { let open = self.set_operand_open(); self.append(open); }
                    self.emit_op(&node.expression);
                    if compound { self.append(")"); }
                    VisitControl::SkipChildren
                }

                fn visit_on_conflict(&mut self, node: &OnConflictNode) -> VisitControl {
                    self.append("ON CONFLICT");
                    if let Some(columns) = &node.columns { self.append(" ("); self.emit_list(columns); self.append(")"); }
                    else if let Some(constraint) = &node.constraint { self.append(" ON CONSTRAINT "); self.emit(constraint); }
                    else if let Some(expression) = &node.index_expression { self.append(" ("); self.emit_op(expression); self.append(")"); }
                    if let Some(where_clause) = &node.index_where { self.append(" "); self.emit(where_clause); }
                    if node.do_nothing == Some(true) { self.append(" DO NOTHING"); }
                    else if let Some(updates) = &node.updates { self.append(" DO UPDATE SET "); self.emit_list(updates); if let Some(where_clause) = &node.update_where { self.append(" "); self.emit(where_clause); } }
                    VisitControl::SkipChildren
                }

                fn visit_on_duplicate_key(&mut self, node: &OnDuplicateKeyNode) -> VisitControl {
                    self.append("ON DUPLICATE KEY UPDATE "); self.emit_list(&node.updates); VisitControl::SkipChildren
                }

                fn visit_or_action(&mut self, node: &OrActionNode) -> VisitControl {
                    self.append_uppercase(&node.action); VisitControl::SkipChildren
                }

                fn visit_column_update(&mut self, node: &ColumnUpdateNode) -> VisitControl {
                    self.emit_op(&node.column);
                    self.append(" = ");
                    self.emit_op(&node.value);
                    VisitControl::SkipChildren
                }

                fn visit_matched(&mut self, node: &MatchedNode) -> VisitControl {
                    if node.not { self.append("NOT "); }
                    self.append("MATCHED");
                    if node.by_source { self.append(" BY SOURCE"); }
                    VisitControl::SkipChildren
                }

                fn visit_select_modifier(&mut self, node: &SelectModifierNode) -> VisitControl {
                    if let Some(raw) = &node.raw_modifier { self.emit_op(raw); }
                    else if let Some(modifier) = node.modifier {
                        self.append(match modifier {
                            SelectModifier::ForKeyShare => "FOR KEY SHARE", SelectModifier::ForNoKeyUpdate => "FOR NO KEY UPDATE",
                            SelectModifier::ForUpdate => "FOR UPDATE", SelectModifier::ForShare => "FOR SHARE",
                            SelectModifier::NoWait => "NOWAIT", SelectModifier::SkipLocked => "SKIP LOCKED", SelectModifier::Distinct => "DISTINCT",
                        });
                    }
                    if let Some(of) = &node.of { if !of.is_empty() { self.append(" OF "); self.emit_list(of); } }
                    VisitControl::SkipChildren
                }

                fn visit_explain(&mut self, node: &ExplainNode) -> VisitControl {
                    self.append("EXPLAIN");
                    if node.options.is_some() || node.format.is_some() {
                        let left = self.left_explain_options_wrapper();
                        let right = self.right_explain_options_wrapper();
                        self.append(" "); self.append(left);
                        if let Some(options) = &node.options {
                            let before = self.sql_mut().len(); self.emit_op(options);
                            let rendered = self.sql_mut()[before..].to_string();
                            if ["#", ";", ")", "--", "/*"].iter().any(|needle| rendered.contains(needle)) { self.set_error(format!("invalid explain options {rendered}")); }
                            if node.format.is_some() { let delimiter = self.explain_options_delimiter(); self.append(delimiter); }
                        }
                        if let Some(format) = node.format { self.append("FORMAT"); let assignment = self.explain_option_assignment(); self.append(assignment); self.append(match format { ExplainFormat::Text => "TEXT", ExplainFormat::Xml => "XML", ExplainFormat::Json => "JSON", ExplainFormat::Yaml => "YAML", ExplainFormat::Traditional => "TRADITIONAL", ExplainFormat::Tree => "TREE" }); }
                        self.append(right);
                    }
                    VisitControl::SkipChildren
                }

                // ----- JSON

                fn visit_json_reference(&mut self, node: &JSONReferenceNode) -> VisitControl {
                    self.emit(&node.reference);
                    self.emit(&node.traversal);
                    VisitControl::SkipChildren
                }

                fn visit_json_path(&mut self, node: &JSONPathNode) -> VisitControl {
                    if let Some(operator) = &node.in_operator { self.emit(operator); }
                    self.append("'$");
                    for leg in &node.path_legs { self.emit(leg); }
                    self.append("'");
                    VisitControl::SkipChildren
                }

                fn visit_json_path_leg(&mut self, node: &JSONPathLegNode) -> VisitControl {
                    let value: Cow<'_, str> = match &node.value {
                        JsonPathLegValue::String(value) => Cow::Borrowed(value),
                        JsonPathLegValue::Number(value) => Cow::Owned(value.to_string()),
                    };
                    match node.leg_type {
                        JsonPathLegType::ArrayLocation => {
                            self.append("[");
                            let escaped = self.sanitize_string_literal(&value);
                            self.append(&escaped);
                            self.append("]");
                        }
                        JsonPathLegType::Member => {
                            self.append(".\"");
                            let escaped = self.sanitize_json_path_member_value(&value);
                            self.append(&escaped);
                            self.append("\"");
                        }
                    }
                    VisitControl::SkipChildren
                }

                fn visit_json_operator_chain(&mut self, node: &JSONOperatorChainNode) -> VisitControl {
                    for (index, value) in node.values.iter().enumerate() {
                        if index + 1 == node.values.len() { self.emit(&node.operator); }
                        else { self.append("->"); }
                        self.emit(value);
                    }
                    VisitControl::SkipChildren
                }

                // ----- Tables and columns

                fn visit_create_table(&mut self, node: &CreateTableNode) -> VisitControl {
                    self.append("CREATE ");
                    if let Some(modifiers) = &node.front_modifiers { if !modifiers.is_empty() { self.emit_list_with(modifiers, " "); self.append(" "); } }
                    if node.temporary == Some(true) { self.append("TEMPORARY "); }
                    self.append("TABLE "); if node.if_not_exists == Some(true) { self.append("IF NOT EXISTS "); }
                    self.emit(&node.table);
                    if node.select_query.is_none()
                        || !node.columns.is_empty()
                        || node.constraints.is_some()
                        || node.indexes.is_some()
                    {
                        self.append(" ("); let mut first = true;
                        for column in &node.columns { if !first { self.append(", "); } first = false; self.emit(column); }
                        if let Some(constraints) = &node.constraints { for constraint in constraints { if !first { self.append(", "); } first = false; self.emit(constraint); } }
                        if let Some(indexes) = &node.indexes { for index in indexes { if !first { self.append(", "); } first = false; self.emit(index); } }
                        self.append(")");
                    }
                    if let Some(on_commit) = node.on_commit { self.append(" ON COMMIT "); self.append(match on_commit { OnCommitAction::PreserveRows => "PRESERVE ROWS", OnCommitAction::DeleteRows => "DELETE ROWS", OnCommitAction::Drop => "DROP" }); }
                    if let Some(modifiers) = &node.end_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
                    if let Some(query) = &node.select_query { self.append(" AS "); self.emit_op(query); }
                    VisitControl::SkipChildren
                }

                fn visit_drop_table(&mut self, node: &DropTableNode) -> VisitControl {
                    self.append("DROP "); if node.temporary == Some(true) { self.append("TEMPORARY "); }
                    self.append("TABLE "); if node.if_exists == Some(true) { self.append("IF EXISTS "); }
                    self.emit(&node.table); if node.cascade == Some(true) { self.append(" CASCADE"); }
                    VisitControl::SkipChildren
                }

                fn visit_alter_table(&mut self, node: &AlterTableNode) -> VisitControl {
                    self.append("ALTER TABLE "); self.emit(&node.table); self.append(" ");
                    let alterations = node.column_alterations.as_deref().unwrap_or_default();
                    let mut separator = "";
                    if let Some(rename_to) = &node.rename_to { self.append(separator); separator = ", "; self.append("RENAME TO "); self.emit(rename_to); }
                    if let Some(schema) = &node.set_schema { self.append(separator); separator = ", "; self.append("SET SCHEMA "); self.emit(schema); }
                    if let Some(rename) = &node.rename_constraint { self.append(separator); separator = ", "; self.emit(rename); }
                    for alteration in alterations {
                        self.append(separator); separator = ", ";
                        match alteration {
                            AlterTableColumnAlterationNode::AddIndex(value) => { self.append("ADD "); self.emit(value); }
                            AlterTableColumnAlterationNode::DropIndex(value) => {
                                self.append("DROP INDEX ");
                                if value.if_exists == Some(true) { self.append("IF EXISTS "); }
                                self.emit(&value.name);
                                if let Some(table) = &value.table { self.append(" ON "); self.emit(table); }
                                if value.cascade == Some(true) { self.append(" CASCADE"); }
                            }
                            _ => self.emit(alteration),
                        }
                    }
                    VisitControl::SkipChildren
                }

                fn visit_column_definition(&mut self, node: &ColumnDefinitionNode) -> VisitControl {
                    if node.if_not_exists == Some(true) { self.append("IF NOT EXISTS "); }
                    self.emit(&node.column); self.append(" "); self.emit_op(&node.data_type);
                    if node.unsigned == Some(true) { self.append(" UNSIGNED"); }
                    if let Some(modifiers) = &node.front_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
                    if let Some(generated) = &node.generated { self.append(" "); self.emit(generated); }
                    if node.identity == Some(true) { self.append(" IDENTITY"); }
                    if let Some(default) = &node.default_to { self.append(" "); self.emit(default); }
                    if node.not_null == Some(true) { self.append(" NOT NULL"); }
                    if node.unique == Some(true) { self.append(" UNIQUE"); }
                    if node.nulls_not_distinct == Some(true) { self.append(" NULLS NOT DISTINCT"); }
                    if node.primary_key == Some(true) { self.append(" PRIMARY KEY"); }
                    if node.auto_increment == Some(true) { let auto = self.auto_increment(); self.append(" "); self.append(auto); }
                    if let Some(references) = &node.references { self.append(" "); self.emit(references); }
                    if let Some(check) = &node.check { self.append(" "); self.emit(check); }
                    if let Some(modifiers) = &node.end_modifiers { if !modifiers.is_empty() { self.append(" "); self.emit_list_with(modifiers, " "); } }
                    VisitControl::SkipChildren
                }

                fn visit_data_type(&mut self, node: &DataTypeNode) -> VisitControl {
                    let value = match &node.data_type {
                        ColumnDataType::Varchar => "varchar", ColumnDataType::Char => "char", ColumnDataType::Text => "text",
                        ColumnDataType::Integer => "integer", ColumnDataType::Int2 => "int2", ColumnDataType::Int4 => "int4", ColumnDataType::Int8 => "int8",
                        ColumnDataType::SmallInt => "smallint", ColumnDataType::BigInt => "bigint", ColumnDataType::Boolean => "boolean",
                        ColumnDataType::Real => "real", ColumnDataType::DoublePrecision => "double precision", ColumnDataType::Float4 => "float4", ColumnDataType::Float8 => "float8",
                        ColumnDataType::Decimal => "decimal", ColumnDataType::Numeric => "numeric", ColumnDataType::Binary => "binary", ColumnDataType::Bytea => "bytea",
                        ColumnDataType::Date => "date", ColumnDataType::DateTime => "datetime", ColumnDataType::Time => "time", ColumnDataType::TimeTz => "time with time zone",
                        ColumnDataType::Timestamp => "timestamp", ColumnDataType::TimestampTz => "timestamp with time zone", ColumnDataType::Serial => "serial", ColumnDataType::BigSerial => "bigserial",
                        ColumnDataType::Uuid => "uuid", ColumnDataType::Json => "json", ColumnDataType::Jsonb => "jsonb", ColumnDataType::DateTime2 => "datetime2",
                        ColumnDataType::Blob => "blob", ColumnDataType::VarBinary => "varbinary", ColumnDataType::Int4Range => "int4range", ColumnDataType::Int4MultiRange => "int4multirange",
                        ColumnDataType::Int8Range => "int8range", ColumnDataType::Int8MultiRange => "int8multirange", ColumnDataType::NumRange => "numrange", ColumnDataType::NumMultiRange => "nummultirange",
                        ColumnDataType::TsRange => "tsrange", ColumnDataType::TsMultiRange => "tsmultirange", ColumnDataType::TsTzRange => "tstzrange", ColumnDataType::TsTzMultiRange => "tstzmultirange",
                        ColumnDataType::DateRange => "daterange", ColumnDataType::DateMultiRange => "datemultirange",
                        ColumnDataType::VarcharN(n) => { self.append(&format!("varchar({n})")); return VisitControl::SkipChildren; },
                        ColumnDataType::CharN(n) => { self.append(&format!("char({n})")); return VisitControl::SkipChildren; },
                        ColumnDataType::DecimalN(p, scale) => { self.append(&format!("decimal({p}, {scale})")); return VisitControl::SkipChildren; },
                        ColumnDataType::NumericN(p, scale) => { self.append(&format!("numeric({p}, {scale})")); return VisitControl::SkipChildren; },
                        ColumnDataType::BinaryN(n) => { self.append(&format!("binary({n})")); return VisitControl::SkipChildren; },
                        ColumnDataType::DateTimeN(n) => { self.append(&format!("datetime({n})")); return VisitControl::SkipChildren; },
                        ColumnDataType::DateTime2N(n) => { self.append(&format!("datetime2({n})")); return VisitControl::SkipChildren; },
                        ColumnDataType::TimeN(n) => { self.append(&format!("time({n})")); return VisitControl::SkipChildren; },
                        ColumnDataType::TimeTzN(n) => { self.append(&format!("time({n}) with time zone")); return VisitControl::SkipChildren; },
                        ColumnDataType::TimestampN(n) => { self.append(&format!("timestamp({n})")); return VisitControl::SkipChildren; },
                        ColumnDataType::TimestampTzN(n) => { self.append(&format!("timestamp({n}) with time zone")); return VisitControl::SkipChildren; },
                        ColumnDataType::VarBinaryN(n) => { self.append(&format!("varbinary({n})")); return VisitControl::SkipChildren; },
                        ColumnDataType::Custom(name) => {
                            if name.trim().is_empty() || !name.chars().all(|c| c.is_alphanumeric() || " _.,()[]".contains(c)) { self.set_error(format!("invalid data type name {name}")); }
                            self.append(name); return VisitControl::SkipChildren;
                        },
                    };
                    self.append(value); VisitControl::SkipChildren
                }

                fn visit_generated(&mut self, node: &GeneratedNode) -> VisitControl {
                    self.append("GENERATED "); if node.always == Some(true) { self.append("ALWAYS "); }
                    if node.by_default == Some(true) { self.append("BY DEFAULT "); } self.append("AS ");
                    if node.identity == Some(true) { self.append("IDENTITY"); }
                    if let Some(expression) = &node.expression { self.append("("); self.inline_depth += 1; self.emit_op(expression); self.inline_depth -= 1; self.append(")"); }
                    if node.stored == Some(true) { self.append(" STORED"); } VisitControl::SkipChildren
                }

                fn visit_add_column(&mut self, node: &AddColumnNode) -> VisitControl {
                    self.append("ADD COLUMN ");
                    self.emit(&node.column);
                    VisitControl::SkipChildren
                }

                fn visit_modify_column(&mut self, node: &ModifyColumnNode) -> VisitControl {
                    self.append("MODIFY COLUMN "); self.emit(&node.column); VisitControl::SkipChildren
                }

                fn visit_alter_column(&mut self, node: &AlterColumnNode) -> VisitControl {
                    // Each change is its own `ALTER COLUMN` action.
                    let mut separator = "";
                    macro_rules! action {
                        () => {{
                            self.append(separator);
                            separator = ", ";
                            self.append("ALTER COLUMN "); self.emit(&node.column); self.append(" ");
                        }};
                    }
                    if let Some(data_type) = &node.data_type {
                        action!();
                        if self.announces_new_column_data_type() { self.append("TYPE "); }
                        self.emit_op(data_type);
                        if let Some(expression) = &node.data_type_expression { self.append(" USING "); self.inline_depth += 1; self.emit(expression); self.inline_depth -= 1; }
                    }
                    if let Some(default) = &node.set_default { action!(); self.append("SET DEFAULT "); self.inline_depth += 1; self.emit_op(default); self.inline_depth -= 1; }
                    if node.drop_default { action!(); self.append("DROP DEFAULT"); }
                    if node.set_not_null { action!(); self.append("SET NOT NULL"); }
                    if node.drop_not_null { action!(); self.append("DROP NOT NULL"); }
                    if separator.is_empty() {
                        self.append("ALTER COLUMN ");
                        self.emit(&node.column);
                    }
                    VisitControl::SkipChildren
                }

                fn visit_rename_column(&mut self, node: &RenameColumnNode) -> VisitControl {
                    self.append("RENAME COLUMN "); self.emit(&node.column); self.append(" TO "); self.emit(&node.rename_to); VisitControl::SkipChildren
                }

                fn visit_drop_column(&mut self, node: &DropColumnNode) -> VisitControl {
                    self.append("DROP COLUMN ");
                    if node.if_exists == Some(true) { self.append("IF EXISTS "); }
                    self.emit(&node.column);
                    VisitControl::SkipChildren
                }

                // ----- Constraints and indexes

                fn visit_references(&mut self, node: &ReferencesNode) -> VisitControl {
                    self.append("REFERENCES ");
                    self.emit(&node.table);
                    self.append(" (");
                    self.emit_list(&node.columns);
                    self.append(")");
                    if let Some(action) = node.on_delete {
                        self.append(" ON DELETE ");
                        self.append(foreign_action(action));
                    }
                    if let Some(action) = node.on_update {
                        self.append(" ON UPDATE ");
                        self.append(foreign_action(action));
                    }
                    VisitControl::SkipChildren
                }

                fn visit_primary_key_constraint(&mut self, node: &PrimaryKeyConstraintNode) -> VisitControl {
                    if let Some(name) = &node.name { self.append("CONSTRAINT "); self.emit(name); self.append(" "); }
                    self.append("PRIMARY KEY ("); self.emit_list(&node.columns); self.append(")");
                    if let Some(deferrable) = node.deferrable { self.append(if deferrable { " DEFERRABLE" } else { " NOT DEFERRABLE" }); }
                    if let Some(initially) = node.initially_deferred { self.append(if initially { " INITIALLY DEFERRED" } else { " INITIALLY IMMEDIATE" }); }
                    VisitControl::SkipChildren
                }

                fn visit_unique_constraint(&mut self, node: &UniqueConstraintNode) -> VisitControl {
                    if let Some(name) = &node.name { self.append("CONSTRAINT "); self.emit(name); self.append(" "); }
                    self.append("UNIQUE"); if node.nulls_not_distinct == Some(true) { self.append(" NULLS NOT DISTINCT"); }
                    self.append(" ("); self.emit_list(&node.columns); self.append(")");
                    if let Some(deferrable) = node.deferrable { self.append(if deferrable { " DEFERRABLE" } else { " NOT DEFERRABLE" }); }
                    if let Some(initially) = node.initially_deferred { self.append(if initially { " INITIALLY DEFERRED" } else { " INITIALLY IMMEDIATE" }); }
                    VisitControl::SkipChildren
                }

                fn visit_check_constraint(&mut self, node: &CheckConstraintNode) -> VisitControl {
                    if let Some(name) = &node.name {
                        self.append("CONSTRAINT ");
                        self.emit(name);
                        self.append(" ");
                    }
                    self.append("CHECK (");
                    self.inline_depth += 1;
                    self.emit_op(&node.expression);
                    self.inline_depth -= 1;
                    self.append(")");
                    VisitControl::SkipChildren
                }

                fn visit_foreign_key_constraint(&mut self, node: &ForeignKeyConstraintNode) -> VisitControl {
                    if let Some(name) = &node.name { self.append("CONSTRAINT "); self.emit(name); self.append(" "); }
                    self.append("FOREIGN KEY ("); self.emit_list(&node.columns); self.append(") ");
                    if (node.on_delete.is_some() && node.references.on_delete.is_some())
                        || (node.on_update.is_some() && node.references.on_update.is_some())
                    {
                        let mut references = node.references.clone();
                        if node.on_delete.is_some() { references.on_delete = None; }
                        if node.on_update.is_some() { references.on_update = None; }
                        self.emit(&references);
                    } else {
                        self.emit(&node.references);
                    }
                    if let Some(action) = node.on_delete { self.append(" ON DELETE "); self.append(foreign_action(action)); }
                    if let Some(action) = node.on_update { self.append(" ON UPDATE "); self.append(foreign_action(action)); }
                    if let Some(deferrable) = node.deferrable { self.append(if deferrable { " DEFERRABLE" } else { " NOT DEFERRABLE" }); }
                    if let Some(initially) = node.initially_deferred { self.append(if initially { " INITIALLY DEFERRED" } else { " INITIALLY IMMEDIATE" }); }
                    VisitControl::SkipChildren
                }

                fn visit_add_constraint(&mut self, node: &AddConstraintNode) -> VisitControl {
                    self.append("ADD ");
                    self.emit(&node.constraint);
                    VisitControl::SkipChildren
                }

                fn visit_drop_constraint(&mut self, node: &DropConstraintNode) -> VisitControl {
                    self.append("DROP CONSTRAINT "); if node.if_exists == Some(true) { self.append("IF EXISTS "); }
                    self.emit(&node.constraint_name);
                    if let Some(modifier) = node.modifier { self.append(match modifier { DropConstraintModifier::Cascade => " CASCADE", DropConstraintModifier::Restrict => " RESTRICT" }); }
                    VisitControl::SkipChildren
                }

                fn visit_rename_constraint(&mut self, node: &RenameConstraintNode) -> VisitControl {
                    self.append("RENAME CONSTRAINT "); self.emit(&node.old_name); self.append(" TO "); self.emit(&node.new_name); VisitControl::SkipChildren
                }

                fn visit_create_index(&mut self, node: &CreateIndexNode) -> VisitControl {
                    self.append("CREATE "); if node.unique == Some(true) { self.append("UNIQUE "); }
                    self.append("INDEX "); if node.if_not_exists == Some(true) { self.append("IF NOT EXISTS "); }
                    self.emit(&node.name);
                    if let Some(table) = &node.table { self.append(" ON "); self.emit(table); }
                    if let Some(using) = &node.using { self.append(" USING "); self.emit(using); }
                    if let Some(columns) = &node.columns { self.append(" ("); self.inline_depth += 1; self.emit_list(columns); self.inline_depth -= 1; self.append(")"); }
                    if node.nulls_not_distinct == Some(true) { self.append(" NULLS NOT DISTINCT"); }
                    if let Some(where_clause) = &node.where_clause { self.append(" "); self.inline_depth += 1; self.emit(where_clause); self.inline_depth -= 1; }
                    VisitControl::SkipChildren
                }

                fn visit_drop_index(&mut self, node: &DropIndexNode) -> VisitControl {
                    self.append("DROP INDEX "); if node.if_exists == Some(true) { self.append("IF EXISTS "); }
                    self.emit(&node.name); if let Some(table) = &node.table { self.append(" ON "); self.emit(table); }
                    if node.cascade == Some(true) { self.append(" CASCADE"); } VisitControl::SkipChildren
                }

                fn visit_add_index(&mut self, node: &AddIndexNode) -> VisitControl {
                    if node.unique == Some(true) { self.append("UNIQUE "); }
                    self.append("INDEX ");
                    if node.if_not_exists == Some(true) { self.append("IF NOT EXISTS "); }
                    self.emit(&node.name);
                    if let Some(columns) = &node.columns { self.append(" ("); self.emit_list(columns); self.append(")"); }
                    if let Some(using) = &node.using { self.append(" USING "); self.emit(using); }
                    VisitControl::SkipChildren
                }

                // ----- Views, schemas and types

                fn visit_create_view(&mut self, node: &CreateViewNode) -> VisitControl {
                    self.append("CREATE ");
                    if node.or_replace == Some(true) { self.append("OR REPLACE "); }
                    if node.materialized == Some(true) { self.append("MATERIALIZED "); }
                    if node.temporary == Some(true) { self.append("TEMPORARY "); }
                    self.append("VIEW "); if node.if_not_exists == Some(true) { self.append("IF NOT EXISTS "); }
                    self.emit(&node.name); self.append(" ");
                    if let Some(columns) = &node.columns { self.append("("); self.emit_list(columns); self.append(") "); }
                    if let Some(query) = &node.as_query { self.append("AS "); self.inline_depth += 1; self.emit(query); self.inline_depth -= 1; }
                    VisitControl::SkipChildren
                }

                fn visit_drop_view(&mut self, node: &DropViewNode) -> VisitControl {
                    self.append("DROP "); if node.materialized == Some(true) { self.append("MATERIALIZED "); }
                    self.append("VIEW "); if node.if_exists == Some(true) { self.append("IF EXISTS "); }
                    self.emit(&node.name); if node.cascade == Some(true) { self.append(" CASCADE"); } VisitControl::SkipChildren
                }

                fn visit_refresh_materialized_view(&mut self, node: &RefreshMaterializedViewNode) -> VisitControl {
                    self.append("REFRESH MATERIALIZED VIEW "); if node.concurrently == Some(true) { self.append("CONCURRENTLY "); }
                    self.emit(&node.name); self.append(if node.with_no_data == Some(true) { " WITH NO DATA" } else { " WITH DATA" }); VisitControl::SkipChildren
                }

                fn visit_create_schema(&mut self, node: &CreateSchemaNode) -> VisitControl {
                    self.append("CREATE SCHEMA ");
                    if node.if_not_exists == Some(true) { self.append("IF NOT EXISTS "); }
                    self.emit(&node.schema);
                    VisitControl::SkipChildren
                }

                fn visit_drop_schema(&mut self, node: &DropSchemaNode) -> VisitControl {
                    self.append("DROP SCHEMA ");
                    if node.if_exists == Some(true) { self.append("IF EXISTS "); }
                    self.emit(&node.schema);
                    if node.cascade == Some(true) { self.append(" CASCADE"); }
                    VisitControl::SkipChildren
                }

                fn visit_create_type(&mut self, node: &CreateTypeNode) -> VisitControl {
                    self.append("CREATE TYPE "); self.emit(&node.name);
                    if let Some(values) = &node.enum_values { self.append(" AS ENUM "); self.emit(values); }
                    VisitControl::SkipChildren
                }

                fn visit_alter_type(&mut self, node: &AlterTypeNode) -> VisitControl {
                    self.append("ALTER TYPE "); self.emit(&node.name); self.append(" ");
                    if let Some(value) = &node.add_value { self.emit(value); }
                    else if let Some(value) = &node.rename_to { self.append("RENAME TO "); self.emit(value); }
                    else if let Some(value) = &node.rename_value { self.emit(value); }
                    else if let Some(value) = &node.set_schema { self.append("SET SCHEMA "); self.emit(value); }
                    VisitControl::SkipChildren
                }

                fn visit_drop_type(&mut self, node: &DropTypeNode) -> VisitControl {
                    self.append("DROP TYPE "); if node.if_exists == Some(true) { self.append("IF EXISTS "); }
                    self.emit(&node.name); if let Some(names) = &node.additional_names { if !names.is_empty() { self.append(", "); self.emit_list(names); } }
                    if node.cascade == Some(true) { self.append(" CASCADE"); } VisitControl::SkipChildren
                }

                fn visit_add_value(&mut self, node: &AddValueNode) -> VisitControl {
                    self.append("ADD VALUE "); if node.if_not_exists == Some(true) { self.append("IF NOT EXISTS "); }
                    self.emit(&node.value); if let Some(neighbor) = &node.neighbor_value { self.append(if node.is_before == Some(true) { " BEFORE " } else { " AFTER " }); self.emit(neighbor); }
                    VisitControl::SkipChildren
                }

                fn visit_rename_value(&mut self, node: &RenameValueNode) -> VisitControl {
                    self.append("RENAME VALUE "); self.emit(&node.old_value); self.append(" TO "); self.emit(&node.new_value); VisitControl::SkipChildren
                }
            }

            template DefaultDialect {
                // ----- State

                fn sql(&self) -> &str {
                    &self.sql
                }
                fn sql_mut(&mut self) -> &mut String {
                    &mut self.sql
                }
                fn parameters(&self) -> &[SqlValue] {
                    &self.parameters
                }
                fn parameters_mut(&mut self) -> &mut Vec<SqlValue> {
                    &mut self.parameters
                }
                fn error_mut(&mut self) -> &mut Option<String> {
                    &mut self.error
                }
                fn inline_depth_mut(&mut self) -> &mut usize {
                    &mut self.inline_depth
                }

                // ----- Output helpers

                fn append(&mut self, value: &str) {
                    self.sql.push_str(value);
                }
                fn append_identifier(&mut self, identifier: &str) {
                    let quotes = [self.left_identifier_wrapper(), self.right_identifier_wrapper()];
                    if quotes.iter().any(|quote| identifier.contains(quote)) {
                        let sanitized = self.sanitize_identifier(identifier);
                        self.append(&sanitized);
                    } else {
                        self.append(identifier);
                    }
                }
                fn num_parameters(&self) -> usize {
                    self.parameters.len()
                }
                fn set_error(&mut self, message: impl Into<String>) {
                    if self.error.is_none() {
                        self.error = Some(message.into());
                    }
                }
                fn unsupported(&mut self, node: &str) -> VisitControl {
                    self.set_error(format!("{node} is not supported by this SQL compiler"));
                    VisitControl::SkipChildren
                }
                fn emit_op(&mut self, node: &OperationNode) {
                    if self.error.is_none() { let _ = walk_node_at(self, node); }
                }
                fn emit<T>(&mut self, node: &T)
                where T: OperationNodeWalk {
                    if self.error.is_none() { let _ = node.walk(self); }
                }
                fn emit_list<T>(&mut self, nodes: &[T])
                where T: OperationNodeWalk {
                    for (index, node) in nodes.iter().enumerate() {
                        if index > 0 { self.append(", "); }
                        self.emit(node);
                    }
                }
                fn emit_list_with<T>(&mut self, nodes: &[T], separator: &str)
                where T: OperationNodeWalk {
                    for (index, node) in nodes.iter().enumerate() {
                        if index > 0 { self.append(separator); }
                        self.emit(node);
                    }
                }
            }

            impl crate::node::visitor::OperationNodeVisitor for $dialect using DefaultVisitor $visitor_overrides
            impl Dialect for $dialect using DefaultDialect $dialect_overrides

        }

        impl $dialect {
            /// Binds `value` and writes its placeholder.
            fn bind_value(&mut self, value: &SqlValue) {
                self.parameters.push(match &mut self.taken {
                    // Moved in by `compile_query_owned`, once rendering is done.
                    Some(taken) => {
                        taken.push(std::ptr::from_ref(value).addr());
                        SqlValue::Null
                    }
                    None => value.clone(),
                });
                self.append_placeholder();
            }

            fn append_uppercase(&mut self, keyword: &str) {
                let start = self.sql.len();
                self.sql.push_str(keyword);
                self.sql[start..].make_ascii_uppercase();
            }
        }

        impl crate::compiler::SqlCompiler for $dialect {
            type State = Self;

            fn check(
                root: &impl OperationNodeWalk,
            ) -> Result<(), crate::compiler::CompileError> {
                crate::compiler::support::check($kind, root)
            }

            fn compile_query_owned(
                mut root: OperationNode,
            ) -> Result<crate::compiler::CompiledQuery, crate::compiler::CompileError> {
                Self::check(&root)?;

                let mut state = Self { taken: Some(Vec::new()), ..Self::default() };
                let _ = root.walk(&mut state);
                if let Some(error) = state.error {
                    return Err(crate::compiler::CompileError(error));
                }
                if let Some(taken) = state.taken {
                    crate::compiler::shared::move_values(&mut root, &taken, &mut state.parameters)?;
                }

                Ok(crate::compiler::CompiledQuery {
                    sql: state.sql,
                    parameters: state.parameters,
                })
            }
        }
    };
}

pub(crate) use impl_default_sql_dialect;
