void REF_run(const struct scenario *scenario, struct snapshot *snapshot)
{
    input = *scenario;
    memset(&output, 0, sizeof(output));
    memset(&node, 0, sizeof(node));
    node.v_iocount = input.iocount; node.v_usecount = input.usecount;
    node.v_writecount = input.writecount; node.v_id = input.vnodeid;
    node.v_lflag = (uint16_t)input.lflag; node.v_flag = input.flag;
    node.v_references = (uint8_t)input.references;
    node.v_type = input.deadtype ? VBAD : 1;
    node.v_data = input.nulldata ? NULL : (void *)(uintptr_t)4;
    node.v_owner = (void *)(uintptr_t)(input.owner ? 2 : 1);
    node.v_mount = input.mounted ? &mount : NULL;
    mount.unmounting = input.unmounting; node.tty = input.tty; node.ubc = input.ubc;
    node.onlist = 1; node.holdcount = 1;
    node.v_lock = input.operation == 1 || input.operation == 9 || input.operation == 11 || input.operation == 13;
    output.result = -99;
    if (!setjmp(escape)) {
        switch (input.operation) {
        case 0: output.result = vnode_get(&node); break;
        case 1: output.result = vnode_get_locked(&node); break;
        case 2: output.result = vnode_getwithvid(&node, input.vid); break;
        case 3: output.result = vnode_getwithvid_drainok(&node, input.vid); break;
        case 4: output.result = vnode_getwithref(&node); break;
        case 5: output.result = vnode_getwithref_noblock(&node); break;
        case 6: output.result = vnode_getalways(&node); break;
        case 7: output.result = vnode_getalways_from_pager(&node); break;
        case 8: output.result = vget_internal(&node, input.vid, input.vflags); break;
        case 9: output.result = vnode_getiocount(&node, input.vid, input.vflags); break;
        case 10: output.result = vnode_put(&node); break;
        case 11: output.result = vnode_put_locked(&node); break;
        case 12: output.result = vnode_put_from_pager(&node); break;
        case 13: vnode_dropiocount(&node); output.result = 0; break;
        default: abort();
        }
    }
    output.iocount = node.v_iocount; output.usecount = node.v_usecount;
    output.lflag = node.v_lflag; output.flag = node.v_flag;
    output.vid = node.v_id; output.references = node.v_references;
    output.locked = node.v_lock; output.holds = node.holdcount; output.onlist = node.onlist;
    *snapshot = output;
}
