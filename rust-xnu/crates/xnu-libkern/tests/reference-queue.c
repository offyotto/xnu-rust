/* Invoke the actual upstream queue functions/macros, not a second model. */
struct reference_object {
    uint64_t id;
    queue_chain_t link;
    uint32_t padding;
    queue_chain_t second;
};

int reference_signed_char(void) { return CHAR_MIN < 0; }
size_t reference_queue_size(void) { return sizeof(struct queue_entry); }
size_t reference_object_size(void) { return sizeof(struct reference_object); }
size_t reference_link_offset(void) { return offsetof(struct reference_object, link); }

void reference_queue_init(queue_t head) { queue_init(head); }
void reference_enqueue_head(queue_t head, queue_entry_t entry) { enqueue_head(head, entry); }
void reference_enqueue_tail(queue_t head, queue_entry_t entry) { enqueue_tail(head, entry); }
queue_entry_t reference_dequeue_head(queue_t head) { return dequeue_head(head); }
queue_entry_t reference_dequeue_tail(queue_t head) { return dequeue_tail(head); }
void reference_remqueue(queue_entry_t entry) { remqueue(entry); }
void reference_insque(queue_entry_t entry, queue_entry_t pred) { insque(entry, pred); }
void reference_requeue_head(queue_t head, queue_entry_t entry) { re_queue_head(head, entry); }
void reference_requeue_tail(queue_t head, queue_entry_t entry) { re_queue_tail(head, entry); }
void reference_movqueue(queue_t old, queue_t new_head) { movqueue(old, new_head); }

void reference_enter(queue_t head, struct reference_object *object) {
    queue_enter(head, object, struct reference_object *, link);
}
void reference_enter_first(queue_t head, struct reference_object *object) {
    queue_enter_first(head, object, struct reference_object *, link);
}
void reference_insert_before(queue_t head, struct reference_object *object, struct reference_object *current) {
    queue_insert_before(head, object, current, struct reference_object *, link);
}
void reference_insert_after(queue_t head, struct reference_object *object, struct reference_object *current) {
    queue_insert_after(head, object, current, struct reference_object *, link);
}
void reference_remove(queue_t head, struct reference_object *object) {
    queue_remove(head, object, struct reference_object *, link);
}
struct reference_object *reference_remove_first(queue_t head) {
    struct reference_object *object;
    queue_remove_first(head, object, struct reference_object *, link);
    return object;
}
struct reference_object *reference_remove_last(queue_t head) {
    struct reference_object *object;
    queue_remove_last(head, object, struct reference_object *, link);
    return object;
}
void reference_new_head(queue_t old, queue_t new_head) {
    queue_new_head(old, new_head, struct reference_object *, link);
}
void reference_assign(queue_t to, queue_t from) {
    queue_assign(to, from, struct reference_object *, link);
}
