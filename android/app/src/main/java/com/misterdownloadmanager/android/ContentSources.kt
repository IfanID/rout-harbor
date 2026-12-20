// ROT -->
package com.misterdownloadmanager.android

import android.content.Context
import android.net.Uri
import android.provider.OpenableColumns
import java.io.FileNotFoundException

/**
 * A file another app handed over as a `content://` address (Rout Gram sends a Telegram file
 * this way): only the address is known here, so its name and size are asked of the provider,
 * and its bytes are read through a descriptor of the provider's own (crates/engine/src/content.rs,
 * through `Platform.call("doc")` and `Docs`).
 */
object ContentSources {
    /**
     * `Platform.call("doc", op, "content://…", arg)` for an address whose provider isn't a picked
     * folder: `stat` (`<size>:<name>`, `none` when there is nothing there), `open` (a descriptor,
     * read only: `arg` `r`), `say` (a word to the app that handed the file over, `arg` `pause`,
     * `resume` or `completed`). `err:<why>` for the rest.
     */
    fun call(context: Context, op: String, uri: Uri, arg: String?): String = when (op) {
        "stat" -> stat(context, uri)?.let { "ok:$it" } ?: "none"
        "open" -> if (arg == "rw") "err:read only" else "ok:" + open(context, uri)
        "say" -> say(context, uri, arg)
        else -> "err:unknown content op $op"
    }

    /**
     * Tells the app that handed the file over what became of the download (`pause`, `resume`,
     * `completed`: `MediaStreamingProvider.call`), so it can stop or drop the copy it prepared.
     * Called off the main thread (the engine's own): the other app may have to start first.
     */
    private fun say(context: Context, uri: Uri, method: String?): String {
        if (method == null || method !in WORDS) {
            return "err:unknown content word $method"
        }
        context.contentResolver.call(uri, method, uri.toString(), null)
        return "ok:"
    }

    /** What is at `uri`: its size and name, as the provider states them. */
    private fun stat(context: Context, uri: Uri): String? =
        context.contentResolver.query(
            uri,
            arrayOf(OpenableColumns.SIZE, OpenableColumns.DISPLAY_NAME),
            null, null, null,
        )?.use {
            if (!it.moveToFirst() || it.isNull(0)) {
                null
            } else {
                // The address's own last part names it when the provider gives no name.
                it.getLong(0).toString() + ":" + (it.getString(1) ?: uri.lastPathSegment.orEmpty())
            }
        }

    /** `uri` opened for reading, its descriptor handed over (the caller closes it). */
    private fun open(context: Context, uri: Uri): Int {
        val pfd = context.contentResolver.openFileDescriptor(uri, "r") ?: throw FileNotFoundException()
        return pfd.detachFd()
    }

    /** The words the other app understands (`MediaStreamingProvider.call`). */
    private val WORDS = setOf("pause", "resume", "completed")
}
// ROT <--
