/* Thin ownership/access wrappers; every ring operation calls pinned C. */
void *ring_oracle_new(uint8_t power, uint8_t writers) {
    struct mpsc_ring *ring = calloc(1, sizeof(*ring));
    assert(ring);
    mpsc_ring_init(ring, power, writers);
    return ring;
}
void ring_oracle_delete(struct mpsc_ring *ring) {
    free(ring->mr_writer_holds);
    free(ring->mr_buffer);
    free(ring);
}
uint32_t ring_oracle_write(struct mpsc_ring *ring, uint8_t writer, const void *data, uint32_t size) {
    return mpsc_ring_write(ring, writer, data, size);
}
mpsc_ring_cursor_t ring_oracle_start(struct mpsc_ring *ring) { return mpsc_ring_read_start(ring); }
bool ring_oracle_advance(struct mpsc_ring *ring, mpsc_ring_cursor_t *cursor, void *target, uint32_t size) {
    return mpsc_ring_cursor_advance(ring, cursor, target, size);
}
void ring_oracle_commit(struct mpsc_ring *ring, mpsc_ring_cursor_t *cursor) { mpsc_ring_cursor_commit(ring, cursor); }
void ring_oracle_finish(struct mpsc_ring *ring, mpsc_ring_cursor_t cursor) { mpsc_ring_read_finish(ring, cursor); }
void ring_oracle_cancel(struct mpsc_ring *ring, mpsc_ring_cursor_t cursor) { mpsc_ring_read_cancel(ring, cursor); }
uint32_t ring_oracle_available(struct mpsc_ring *ring) {
    return ring->mr_capacity - (ring->mr_head_tail.mrht_head - ring->mr_head_tail.mrht_tail);
}
uint32_t ring_oracle_head(struct mpsc_ring *ring) { return ring->mr_head_tail.mrht_head; }
uint32_t ring_oracle_tail(struct mpsc_ring *ring) { return ring->mr_head_tail.mrht_tail; }
void ring_oracle_bytes(struct mpsc_ring *ring, void *target) { memcpy(target, ring->mr_buffer, ring->mr_capacity); }
size_t ring_oracle_cursor_size(void) { return sizeof(mpsc_ring_cursor_t); }
size_t ring_oracle_cursor_alignment(void) { return _Alignof(mpsc_ring_cursor_t); }
size_t ring_oracle_cursor_position_offset(void) { return offsetof(mpsc_ring_cursor_t, mrc_pos); }
size_t ring_oracle_cursor_limit_offset(void) { return offsetof(mpsc_ring_cursor_t, mrc_limit); }
