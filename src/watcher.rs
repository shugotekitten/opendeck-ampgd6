use futures_lite::StreamExt;
use mirajazz::{
    device::{DeviceWatcher, list_devices},
    error::MirajazzError,
    types::{DeviceLifecycleEvent, HidDeviceInfo},
};
use openaction::OUTBOUND_EVENT_MANAGER;
use std::time::Duration;
use tokio_util::{sync::CancellationToken, task::TaskTracker};

use crate::{
    DEVICES, TOKENS, TRACKER,
    device::device_task,
    mappings::{CandidateDevice, DEVICE_NAMESPACE, Kind, QUERIES},
};

/// How often the plugin re-checks the HID bus while running. The watcher only
/// reports hotplug events; a device can disappear and come back as the same
/// node (suspend/resume, hub reset) without those events, so the periodic scan
/// makes sure a device task is running for every device that is present.
const RESCAN_INTERVAL: Duration = Duration::from_secs(10);

fn get_device_id(dev: &HidDeviceInfo) -> Option<String> {
    let kind = Kind::from_vid_pid(dev.vendor_id, dev.product_id)?;

    match kind.protocol_version() {
        2 | 3 => Some(format!(
            "{}-{}",
            DEVICE_NAMESPACE,
            dev.serial_number.clone()?,
        )),
        1 => {
            // All the "v1" devices share the same serial. Hardcode it because Windows returns invalid serial for them
            // Also suffix v1 devices with the
            Some(format!(
                "{}-355499441494-{}",
                DEVICE_NAMESPACE,
                kind.id_suffix()
            ))
        }
        _ => unreachable!(),
    }
}

fn device_info_to_candidate(dev: HidDeviceInfo) -> Option<CandidateDevice> {
    let id = get_device_id(&dev)?;
    let kind = Kind::from_vid_pid(dev.vendor_id, dev.product_id)?;

    Some(CandidateDevice { id, dev, kind })
}

/// Returns devices that matches known pid/vid pairs
async fn get_candidates() -> Result<Vec<CandidateDevice>, MirajazzError> {
    log::debug!("Looking for candidate devices");

    let mut candidates: Vec<CandidateDevice> = Vec::new();

    for dev in list_devices(&QUERIES).await? {
        if let Some(candidate) = device_info_to_candidate(dev.clone()) {
            candidates.push(candidate);
        } else {
            continue;
        }
    }

    Ok(candidates)
}

/// Starts a device task unless one is already running for this device.
async fn ensure_device_task(candidate: CandidateDevice, tracker: &TaskTracker) {
    if DEVICES.read().await.contains_key(&candidate.id) {
        return;
    }

    let token = CancellationToken::new();

    {
        let mut tokens = TOKENS.write().await;
        if tokens.contains_key(&candidate.id) {
            return;
        }
        tokens.insert(candidate.id.clone(), token.clone());
    }

    log::debug!("Spawning task for device: {:?}", candidate);
    tracker.spawn(device_task(candidate, token));
}

pub async fn watcher_task(token: CancellationToken) -> Result<(), MirajazzError> {
    let tracker = TRACKER.lock().await.clone();

    // Scans for connected devices that (possibly) we can use
    let candidates = get_candidates().await?;

    log::info!("Looking for connected devices");

    for candidate in candidates {
        log::info!("New candidate {:#?}", candidate);
        ensure_device_task(candidate, &tracker).await;
    }

    let mut watcher = DeviceWatcher::new();
    let mut watcher_stream = watcher.watch(&QUERIES).await?;

    log::info!("Watcher is ready");

    let mut rescan = tokio::time::interval(RESCAN_INTERVAL);
    rescan.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
        let ev = tokio::select! {
            v = watcher_stream.next() => v,
            _ = rescan.tick() => {
                match get_candidates().await {
                    Ok(candidates) => {
                        for candidate in candidates {
                            ensure_device_task(candidate, &tracker).await;
                        }
                    }
                    Err(err) => log::warn!("Device rescan failed: {}", err),
                }
                continue;
            }
            _ = token.cancelled() => None
        };

        if let Some(ev) = ev {
            log::info!("New device event: {:?}", ev);

            match ev {
                DeviceLifecycleEvent::Connected(info) => {
                    if let Some(candidate) = device_info_to_candidate(info) {
                        ensure_device_task(candidate, &tracker).await;
                    }
                }
                DeviceLifecycleEvent::Disconnected(info) => {
                    let id = get_device_id(&info)
                        .expect("Unable to get device id, check mappings in Kind::from_vid_pid");

                    if let Some(token) = TOKENS.write().await.remove(&id) {
                        log::info!("Sending cancel request for {}", id);
                        token.cancel();
                    }

                    DEVICES.write().await.remove(&id);

                    if let Some(outbound) = OUTBOUND_EVENT_MANAGER.lock().await.as_mut() {
                        outbound.deregister_device(id.clone()).await.ok();
                    }

                    log::info!("Disconnected device {}", id);
                }
            }
        } else {
            log::info!("Watcher is shutting down");

            break Ok(());
        }
    }
}
