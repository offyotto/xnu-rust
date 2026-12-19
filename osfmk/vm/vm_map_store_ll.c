/*
 * Copyright (c) 2009 Apple Inc. All rights reserved.
 *
 * @APPLE_OSREFERENCE_LICENSE_HEADER_START@
 *
 * This file contains Original Code and/or Modifications of Original Code
 * as defined in and that are subject to the Apple Public Source License
 * Version 2.0 (the 'License'). You may not use this file except in
 * compliance with the License. The rights granted to you under the License
 * may not be used to create, or enable the creation or redistribution of,
 * unlawful or unlicensed copies of an Apple operating system, or to
 * circumvent, violate, or enable the circumvention or violation of, any
 * terms of an Apple operating system software license agreement.
 *
 * Please obtain a copy of the License at
 * http://www.opensource.apple.com/apsl/ and read it before using this file.
 *
 * The Original Code and all software distributed under the License are
 * distributed on an 'AS IS' basis, WITHOUT WARRANTY OF ANY KIND, EITHER
 * EXPRESS OR IMPLIED, AND APPLE HEREBY DISCLAIMS ALL SUCH WARRANTIES,
 * INCLUDING WITHOUT LIMITATION, ANY WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE, QUIET ENJOYMENT OR NON-INFRINGEMENT.
 * Please see the License for the specific language governing rights and
 * limitations under the License.
 *
 * @APPLE_OSREFERENCE_LICENSE_HEADER_END@
 */

#include <vm/vm_map_internal.h>
#include <vm/vm_map_store_rust.h>

/* XNU_RUST_VM_MAP_LL_ADAPTER_BEGIN */
#if XNU_USE_RUST_VM_MAP_STORE
/* Caller retains the original map lock/exclusive copy ownership. Do not
 * reinterpret entry/header layouts or packed predecessor fields in Rust. */
static void *
rust_map_next(void *entry)
{
	return ((vm_map_entry_t)entry)->vme_next;
}
static void *
rust_map_prev(void *entry)
{
	return VME_PREV((vm_map_entry_t)entry);
}
static uint64_t
rust_map_start(void *entry)
{
	return ((vm_map_entry_t)entry)->vme_start;
}
static uint64_t
rust_map_end(void *entry)
{
	return ((vm_map_entry_t)entry)->vme_end;
}
static void
rust_map_set_next(void *entry, void *next)
{
	((vm_map_entry_t)entry)->vme_next = next;
}
static void
rust_map_set_prev(void *entry, void *prev)
{
	VME_PREV_SET((vm_map_entry_t)entry, prev);
}
static void
rust_map_set_header_next(void *hdr, void *next)
{
	((struct vm_map_header *)hdr)->links.next = next;
}
static void
rust_map_set_header_prev(void *hdr, void *prev)
{
	VMH_PREV_SET((struct vm_map_header *)hdr, prev);
}
static void
rust_map_adjust_count(void *hdr, int32_t delta)
{
	((struct vm_map_header *)hdr)->nentries += delta;
}
static void
rust_map_set_count(void *hdr, int32_t count)
{
	((struct vm_map_header *)hdr)->nentries = count;
}
static const struct xnu_rust_vm_map_store_hooks rust_map_store_hooks = {
	.next = rust_map_next,
	.prev = rust_map_prev,
	.start = rust_map_start,
	.end = rust_map_end,
	.set_next = rust_map_set_next,
	.set_prev = rust_map_set_prev,
	.set_header_next = rust_map_set_header_next,
	.set_header_prev = rust_map_set_header_prev,
	.adjust_count = rust_map_adjust_count,
	.set_count = rust_map_set_count,
};
#endif
/* XNU_RUST_VM_MAP_LL_ADAPTER_END */

bool
first_free_is_valid_ll(vm_map_t map)
{
#if XNU_USE_RUST_VM_MAP_STORE
	vm_map_entry_t entry = xnu_rust_vm_map_first_free(&rust_map_store_hooks,
	    vm_map_to_entry(map), vm_map_to_entry(map), VM_MAP_PAGE_MASK(map));
	if (map->first_free != entry) {
		printf("Bad first_free for map %p: %p should be %p\n",
		    map, map->first_free, entry);
		return FALSE;
	}
	return TRUE;
#else
	vm_map_offset_t map_page_mask = VM_MAP_PAGE_MASK(map);
	vm_map_entry_t  entry, next;

	entry = vm_map_to_entry(map);
	next = entry->vme_next;
	while (vm_map_trunc_page(next->vme_start, map_page_mask) ==
	    vm_map_trunc_page(entry->vme_end, map_page_mask) ||
	    (vm_map_trunc_page(next->vme_start, map_page_mask) ==
	    vm_map_trunc_page(entry->vme_start, map_page_mask) &&
	    next != vm_map_to_entry(map))) {
		entry = next;
		next = entry->vme_next;
		if (entry == vm_map_to_entry(map)) {
			break;
		}
	}
	if (map->first_free != entry) {
		printf("Bad first_free for map %p: %p should be %p\n",
		    map, map->first_free, entry);
		return FALSE;
	}
	return TRUE;
#endif
}

void
vm_map_store_init_ll(struct vm_map_header *hdr)
{
#if XNU_USE_RUST_VM_MAP_STORE
	xnu_rust_vm_map_init(&rust_map_store_hooks, hdr, CAST_TO_VM_MAP_ENTRY(hdr));
#else
	hdr->links.next = CAST_TO_VM_MAP_ENTRY(hdr);
	VMH_PREV_SET(hdr, CAST_TO_VM_MAP_ENTRY(hdr));
#endif
}

void
vm_map_store_entry_link_ll(
	struct vm_map_header   *hdr,
	vm_map_entry_t          after_where,
	vm_map_entry_t          entry)
{
#if XNU_USE_RUST_VM_MAP_STORE
	assert(VM_MAP_PAGE_ALIGNED(entry->vme_start,
	    VM_MAP_HDR_PAGE_MASK(hdr)));
	assert(VM_MAP_PAGE_ALIGNED(entry->vme_end,
	    VM_MAP_HDR_PAGE_MASK(hdr)));
	xnu_rust_vm_map_link(&rust_map_store_hooks, hdr, after_where, entry);
#else
	assert(VM_MAP_PAGE_ALIGNED(entry->vme_start,
	    VM_MAP_HDR_PAGE_MASK(hdr)));
	assert(VM_MAP_PAGE_ALIGNED(entry->vme_end,
	    VM_MAP_HDR_PAGE_MASK(hdr)));
	hdr->nentries++;
	VME_PREV_SET(entry, after_where);
	entry->vme_next = after_where->vme_next;
	VME_PREV(entry)->vme_next = entry;
	VME_PREV_SET(entry->vme_next, entry);
#endif
}

void
vm_map_store_entry_unlink_ll(struct vm_map_header *hdr, vm_map_entry_t entry)
{
#if XNU_USE_RUST_VM_MAP_STORE
	xnu_rust_vm_map_unlink(&rust_map_store_hooks, hdr, entry);
#else
	hdr->nentries--;
	VME_PREV_SET(entry->vme_next, VME_PREV(entry));
	VME_PREV(entry)->vme_next = entry->vme_next;
#endif
}

void
vm_map_store_copy_reset_ll(
	vm_map_copy_t           copy,
	__unused vm_map_entry_t entry,
	__unused int            nentries)
{
#if XNU_USE_RUST_VM_MAP_STORE
	xnu_rust_vm_map_copy_reset(&rust_map_store_hooks, &copy->cpy_hdr,
	    vm_map_copy_to_entry(copy));
#else
	copy->cpy_hdr.nentries = 0;
	vm_map_copy_first_entry(copy) = vm_map_copy_to_entry(copy);
	VMH_PREV_SET(&copy->cpy_hdr, vm_map_copy_to_entry(copy));
#endif
}

/*
 *	UPDATE_FIRST_FREE:
 *
 *	Updates the map->first_free pointer to the
 *	entry immediately before the first hole in the map.
 *      The map should be locked.
 */
void
update_first_free_ll(vm_map_t map, vm_map_entry_t new_first_free)
{
#if XNU_USE_RUST_VM_MAP_STORE
	/* Disabled paths may pass NULL: retain the policy guard before traversal. */
	if (map->holelistenabled || map->disable_vmentry_reuse) {
		return;
	}
	map->first_free = xnu_rust_vm_map_first_free(&rust_map_store_hooks,
	    vm_map_to_entry(map), new_first_free, VM_MAP_PAGE_MASK(map));
	assert(first_free_is_valid(map));
#else
	vm_map_offset_t map_page_mask = VM_MAP_PAGE_MASK(map);
	vm_map_entry_t  next;

	if (map->holelistenabled || map->disable_vmentry_reuse) {
		return;
	}

	next = new_first_free->vme_next;
	while (vm_map_trunc_page(next->vme_start, map_page_mask) ==
	    vm_map_trunc_page(new_first_free->vme_end, map_page_mask) ||
	    (vm_map_trunc_page(next->vme_start, map_page_mask) ==
	    vm_map_trunc_page(new_first_free->vme_start, map_page_mask) &&
	    next != vm_map_to_entry(map))) {
		new_first_free = next;
		next = new_first_free->vme_next;
		if (new_first_free == vm_map_to_entry(map)) {
			break;
		}
	}

	map->first_free = new_first_free;
	assert(first_free_is_valid(map));
#endif
}
