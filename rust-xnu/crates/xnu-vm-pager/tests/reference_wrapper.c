void REF_run(const struct scenario *scenario, struct snapshot *snapshot) {
    input = *scenario;
    memset(&output, 0, sizeof(output));
    memset(&compressor_pager_stats, 0, sizeof(compressor_pager_stats));
    static struct pager pager;
    pager.cpgr_num_slots = input.slots;
    pager.slot = input.slot;
    output.result = -777;
    output.fault = -888;
    output.delta = -999;
    if (setjmp(escape) == 0) {
        void *head = NULL;
        char scratch[1];
        expected_head = &head;
        expected_scratch = scratch;
        switch (input.operation) {
        case 0:
            output.result = compressor_memory_object_data_request(&pager, input.offset,
                input.length, 0, NULL);
            break;
        case 1:
            output.result = vm_compressor_pager_get(&pager, input.offset, input.page,
                &output.fault, input.flags, &output.delta);
            break;
        case 2:
            output.result = vm_compressor_pager_put(&pager, input.offset, input.page,
                &head, scratch, &output.delta, input.flags);
            break;
        default: abort();
        }
    }
    output.slot = pager.slot;
    output.queries = compressor_pager_stats.data_requests;
    output.gets = compressor_pager_stats.get;
    output.puts = compressor_pager_stats.put;
    *snapshot = output;
}
