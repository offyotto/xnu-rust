#define NODE_COUNT 64
struct kmsg_fixture {
	circle_queue_head_t queues[3];
	struct ipc_kmsg nodes[NODE_COUNT];
};
struct mock_thread { circle_queue_head_t ith_messages; };
static _Thread_local struct mock_thread current;
#define current_thread() (&current)

/* Real delayed-destroy wrapper bodies are inserted before dispatch below. */
