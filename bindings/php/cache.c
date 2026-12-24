/* Compiled styles and locales, which stay in the memory of the process.
 *
 * They are found by the SHA-256 of their content, so nobody can make a style that is
 * taken for another one. */

#include "php_citeprocx.h"

#ifdef ZTS
/* Handles can be used by several threads at once, but the table and the numbers of
 * references cannot. */
static MUTEX_T mutex;
#define LOCK() tsrm_mutex_lock(mutex)
#define UNLOCK() tsrm_mutex_unlock(mutex)
#else
#define LOCK()
#define UNLOCK()
#endif

/* The one that was not used for the longest time comes first. */
static HashTable table;
static size_t used, size;

static void release(citeprocx_shared *shared)
{
	if (--shared->references != 0) {
		return;
	}
	if (shared->is_style) {
		cpx_style_free(shared->handle);
	} else {
		cpx_locale_free(shared->handle);
	}
	pefree(shared, 1);
}

void citeprocx_cache_init(void)
{
#ifdef ZTS
	mutex = tsrm_mutex_alloc();
#endif
	zend_hash_init(&table, 0, NULL, NULL, 1);
	size = (size_t) CITEPROCX_G(cache_size);
	used = 0;
}

void citeprocx_cache_shutdown(void)
{
	citeprocx_shared *shared;
	ZEND_HASH_FOREACH_PTR(&table, shared) {
		release(shared);
	} ZEND_HASH_FOREACH_END();
	zend_hash_destroy(&table);
#ifdef ZTS
	tsrm_mutex_free(mutex);
#endif
}

/* Returns a reference for the caller, or null. */
citeprocx_shared *citeprocx_cache_find(const unsigned char *key)
{
	const char *name = (const char *) key;
	LOCK();
	citeprocx_shared *shared = zend_hash_str_find_ptr(&table, name, CITEPROCX_KEY);
	if (shared != NULL) {
		shared->references++;
		/* Now it is the last one. */
		zend_hash_str_del(&table, name, CITEPROCX_KEY);
		zend_hash_str_add_ptr(&table, name, CITEPROCX_KEY, shared);
	}
	UNLOCK();
	return shared;
}

/* Takes a new handle and returns a reference for the caller. */
citeprocx_shared *citeprocx_cache_add(
	bool is_style, void *handle, size_t bytes, const unsigned char *key)
{
	citeprocx_shared *shared = pemalloc(sizeof(*shared), 1);
	shared->references = 1;
	shared->is_style = is_style;
	shared->handle = handle;
	shared->bytes = bytes;
	memcpy(shared->key, key, CITEPROCX_KEY);
	if (bytes > size) {
		return shared;
	}
	LOCK();
	/* Another thread can have added the same at the same time. */
	if (zend_hash_str_add_ptr(&table, (const char *) key, CITEPROCX_KEY, shared) != NULL) {
		shared->references++;
		used += bytes;
		citeprocx_shared *oldest;
		zend_string *name;
		ZEND_HASH_FOREACH_STR_KEY_PTR(&table, name, oldest) {
			if (used <= size) {
				break;
			}
			used -= oldest->bytes;
			zend_hash_del(&table, name);
			release(oldest);
		} ZEND_HASH_FOREACH_END();
	}
	UNLOCK();
	return shared;
}

void citeprocx_shared_release(citeprocx_shared *shared)
{
	LOCK();
	release(shared);
	UNLOCK();
}
