use libbrat_config::SwimlanesConfig;
use libbrat_swimlane::{SwimlaneError, SwimlaneScheduler};
use tempfile::tempdir;

#[test]
fn assigns_to_the_least_loaded_team_with_configured_or_default_engine() {
    let dir = tempdir().unwrap();
    let config = SwimlanesConfig {
        teams: vec!["api".into(), "web".into()],
        engines: [("api".into(), "claude".into())].into(),
        ..Default::default()
    };
    let mut scheduler = SwimlaneScheduler::from_config(&config, dir.path()).unwrap();
    let lanes = scheduler.lanes();
    assert_eq!(lanes.len(), 2);
    assert_eq!(lanes[0].team, "api");
    assert_eq!(lanes[0].engine_name, "claude");
    assert_eq!(lanes[1].team, "web");
    assert_eq!(lanes[1].engine_name, "codex");

    let first = scheduler
        .assign_task("one".into(), "api".into(), vec!["api.rs".into()])
        .unwrap();
    let second = scheduler
        .assign_task("two".into(), "web".into(), vec!["index.html".into()])
        .unwrap();
    assert_ne!(first.lane_id, second.lane_id);
    assert_eq!(scheduler.active_count(), 2);
    assert_eq!(scheduler.queued_count(), 0);
    assert_eq!(scheduler.total_workload(), 2);
}

#[test]
fn starts_idle_lane_immediately_and_promotes_in_fifo_order() {
    let dir = tempdir().unwrap();
    let config = SwimlanesConfig {
        teams: vec!["backend".into()],
        ..Default::default()
    };
    let mut scheduler = SwimlaneScheduler::from_config(&config, dir.path()).unwrap();
    let lane_id = scheduler.lanes()[0].lane_id.clone();
    let tasks = ["one", "two", "three"];
    for (i, task) in tasks.iter().enumerate() {
        scheduler
            .assign_task(
                task.to_string(),
                "backend".into(),
                vec![format!("{task}.rs")],
            )
            .unwrap();
        assert_eq!(scheduler.active_count(), 1);
        assert_eq!(scheduler.queued_count(), i);
        assert_eq!(scheduler.total_workload(), i + 1);
    }

    assert!(matches!(
        scheduler.release_lane("missing"),
        Err(SwimlaneError::LaneNotFound(id)) if id == "missing"
    ));
    for (i, task) in tasks.iter().enumerate() {
        let lane = &scheduler.lanes()[0];
        assert_eq!(lane.active_task.as_ref().unwrap().task_id, *task);
        assert_eq!(lane.queue_len(), tasks.len() - i - 1);
        scheduler.release_lane(&lane_id).unwrap();
        assert_eq!(scheduler.total_workload(), tasks.len() - i - 1);
    }
    assert_eq!(scheduler.active_count(), 0);
    assert_eq!(scheduler.queued_count(), 0);
}
