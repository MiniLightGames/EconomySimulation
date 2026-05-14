use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use sim_core::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub trigger: RuleTrigger,
    pub conditions: Vec<RuleCondition>,
    pub effects: Vec<RuleEffect>,
    pub priority: u32,
    pub cooldown_ticks: u32,
    pub last_triggered: u64,
    pub max_per_tick: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RuleTrigger {
    OnTickStart,
    OnTickEnd,
    OnPriceChanged { product_id: ProductId },
    OnShortageStarted { product_id: ProductId },
    OnLawPassed { law_id: LawId },
    OnWarStarted,
    OnCompanyBankrupt,
    ScheduledWeekly,
    ScheduledMonthly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleCondition {
    pub field: String,
    pub operator: ConditionOp,
    pub value: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ConditionOp {
    GreaterThan,
    LessThan,
    Equal,
    NotEqual,
    GreaterOrEqual,
    LessOrEqual,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RuleEffect {
    ModifyField { target: String, field: String, operation: String, value: f64 },
    CreateEvent { event_type: String, description: String },
    SpawnEntity { entity_type: String },
    TriggerNotification { message: String },
}

#[derive(Resource, Debug, Clone, Default, Serialize, Deserialize)]
pub struct RuleRegistry {
    pub rules: Vec<Rule>,
}

impl RuleRegistry {
    pub fn register(&mut self, rule: Rule) {
        self.rules.push(rule);
    }

    pub fn rules_for_trigger(&self, trigger: &RuleTrigger) -> Vec<&Rule> {
        self.rules
            .iter()
            .filter(|r| std::mem::discriminant(&r.trigger) == std::mem::discriminant(trigger))
            .collect()
    }
}

/// Executes rules that match the current tick triggers.
pub fn rule_engine_system(
    tick: Res<TickCounter>,
    mut rule_registry: ResMut<RuleRegistry>,
) {
    let current_tick = tick.current_tick;

    for rule in rule_registry.rules.iter_mut() {
        if current_tick - rule.last_triggered < rule.cooldown_ticks as u64 {
            continue;
        }

        match &rule.trigger {
            RuleTrigger::OnTickStart | RuleTrigger::OnTickEnd => {
                rule.last_triggered = current_tick;
            }
            RuleTrigger::ScheduledWeekly => {
                if current_tick % 1 == 0 {
                    rule.last_triggered = current_tick;
                }
            }
            RuleTrigger::ScheduledMonthly => {
                if current_tick % 4 == 0 {
                    rule.last_triggered = current_tick;
                }
            }
            _ => {}
        }
    }
}
