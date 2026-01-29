# Day 4 Fixes and Day 5 Implementation

## Day 4 Fixes
- [ ] Add reconcile_success_total and reconcile_failure_total counters
- [ ] Track if any action failed permanently during reconciliation
- [ ] Increment appropriate counter at end of Apply command

## Day 5 Implementation
- [ ] Add semaphore for bounded concurrency (max 4 concurrent actions)
- [ ] Modify action execution to be concurrent using tokio::spawn and semaphore
- [ ] Add new metrics: inflight_actions (gauge), concurrent_actions_max (gauge), rate_limited_total (counter)
- [ ] Update rate_limited_total when backoff occurs
- [ ] Track and update concurrent_actions_max gauge
- [ ] Track inflight_actions gauge during execution

## Testing
- [ ] Verify concurrency limit is respected
- [ ] Check metrics output
- [ ] Ensure deterministic and safe execution
