use super::*;

extern "system" fn never(_: *mut c_void, _: bool) {
    unreachable!("a refused callback ran");
}

#[test]
fn a_queue_whose_thread_is_refused_is_not_made_and_a_delayed_callback_is_refused() {
    if !crate::refused::in_child(concat!(
        module_path!(),
        "::a_queue_whose_thread_is_refused_is_not_made_and_a_delayed_callback_is_refused"
    )) {
        return;
    }
    let (manual, serialized) = (Mode::Manual as u32, Mode::Serialized as u32);
    for (work, completion) in [(serialized, manual), (manual, serialized)] {
        let mut queue = std::ptr::null();
        assert_eq!(XTaskQueueCreate(work, completion, &mut queue), E_OUTOFMEMORY);
        assert!(queue.is_null());
    }

    let mut queue = std::ptr::null();
    assert_eq!(XTaskQueueCreate(manual, manual, &mut queue), S_OK);
    assert_eq!(
        XTaskQueueSubmitDelayedCallback(queue, WORK, 5, std::ptr::null_mut(), Some(never)),
        E_OUTOFMEMORY
    );
    // The refused callback holds nothing: this would wait for it for ever.
    assert_eq!(XTaskQueueTerminate(queue, true, std::ptr::null_mut(), None), S_OK);
    XTaskQueueCloseHandle(queue);
}
