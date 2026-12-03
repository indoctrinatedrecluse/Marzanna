use std::collections::{HashMap, VecDeque};
use std::sync::RwLock;
use std::time::{Duration, Instant};

use marzanna_protocol::{AutomationRule, ProcessEntry, RuleAction, RuleCondition, RuleEvent};

use crate::telemetry;

pub struct RulesEngine {
    rules: RwLock<Vec<AutomationRule>>,
    events: RwLock<VecDeque<RuleEvent>>,
    cooldowns: RwLock<HashMap<(String, u32), Instant>>,
}

impl RulesEngine {
    pub fn new() -> Self {
        Self {
            rules: RwLock::new(Vec::new()),
            events: RwLock::new(VecDeque::with_capacity(64)),
            cooldowns: RwLock::new(HashMap::new()),
        }
    }

    pub fn list_rules(&self) -> Vec<AutomationRule> {
        self.rules.read().expect("rules lock poisoned").clone()
    }

    pub fn upsert_rule(&self, rule: AutomationRule) {
        let mut rules = self.rules.write().expect("rules lock poisoned");
        if let Some(existing) = rules.iter_mut().find(|r| r.id == rule.id) {
            *existing = rule;
        } else {
            rules.push(rule);
        }
    }

    pub fn delete_rule(&self, id: &str) -> bool {
        let mut rules = self.rules.write().expect("rules lock poisoned");
        let before = rules.len();
        rules.retain(|r| r.id != id);
        rules.len() != before
    }

    pub fn recent_events(&self) -> Vec<RuleEvent> {
        self.events
            .read()
            .expect("events lock poisoned")
            .iter()
            .cloned()
            .collect()
    }

    pub fn evaluate(&self, timestamp_ms: u64, processes: &[ProcessEntry]) {
        let rules = self.list_rules();
        if rules.is_empty() {
            return;
        }

        let now = Instant::now();
        let my_pid = std::process::id();

        // Periodically prune expired cooldowns to keep map bounded
        {
            let mut cd = self.cooldowns.write().expect("cooldowns lock poisoned");
            if cd.len() > 256 {
                cd.retain(|_, ts| now.duration_since(*ts) < Duration::from_secs(60));
            }
        }

        for rule in rules
            .iter()
            .filter(|r| r.enabled && !r.process_pattern.trim().is_empty())
        {
            let pat = rule.process_pattern.trim().to_lowercase();
            for proc_ in processes {
                if proc_.pid == my_pid || proc_.pid <= 4 {
                    continue;
                }
                if !proc_.name.to_lowercase().contains(&pat) {
                    continue;
                }

                let triggered = match rule.condition {
                    RuleCondition::CpuAbovePercent(limit) => proc_.cpu_percent >= limit,
                    RuleCondition::MemoryAboveMiB(limit_mib) => {
                        (proc_.memory_bytes / 1_048_576) >= limit_mib
                    }
                };
                if !triggered {
                    continue;
                }

                let key = (rule.id.clone(), proc_.pid);
                {
                    let mut cd = self.cooldowns.write().expect("cooldowns lock poisoned");
                    if let Some(prev) = cd.get(&key)
                        && now.duration_since(*prev) < Duration::from_secs(30)
                    {
                        continue;
                    }
                    cd.insert(key, now);
                }

                let detail = match rule.action {
                    RuleAction::Alert => format!(
                        "Ward alert: {} (PID {}) exceeded threshold",
                        proc_.name, proc_.pid
                    ),
                    RuleAction::Freeze => telemetry::suspend_process(proc_.pid)
                        .unwrap_or_else(|e| format!("Freeze failed: {e}")),
                    RuleAction::Exorcise => telemetry::kill_process(proc_.pid)
                        .unwrap_or_else(|e| format!("Exorcise failed: {e}")),
                };

                let mut events = self.events.write().expect("events lock poisoned");
                if events.len() >= 32 {
                    events.pop_front();
                }
                events.push_back(RuleEvent {
                    timestamp_ms,
                    rule_name: rule.name.clone(),
                    pid: proc_.pid,
                    process_name: proc_.name.clone(),
                    action: rule.action,
                    detail,
                });
            }
        }
    }
}
