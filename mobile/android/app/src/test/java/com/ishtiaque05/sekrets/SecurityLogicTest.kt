package com.ishtiaque05.sekrets

import com.ishtiaque05.sekrets.data.ThemeMode
import com.ishtiaque05.sekrets.data.VaultRepository
import com.ishtiaque05.sekrets.ui.SekretsViewModel
import com.ishtiaque05.sekrets.ui.defaultGeneratorOptions
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SecurityLogicTest {

    @Test
    fun autoLockTriggersAtFiveMinutes() {
        val lastActivity = 1_000_000L
        assertFalse(
            SekretsViewModel.shouldAutoLock(
                lastActivityElapsedMs = lastActivity,
                nowElapsedMs = lastActivity + SekretsViewModel.AUTO_LOCK_TIMEOUT_MS - 1L,
            ),
        )
        assertTrue(
            SekretsViewModel.shouldAutoLock(
                lastActivityElapsedMs = lastActivity,
                nowElapsedMs = lastActivity + SekretsViewModel.AUTO_LOCK_TIMEOUT_MS,
            ),
        )
        assertTrue(
            SekretsViewModel.shouldAutoLock(
                lastActivityElapsedMs = lastActivity,
                nowElapsedMs = lastActivity + SekretsViewModel.AUTO_LOCK_TIMEOUT_MS + 30_000L,
            ),
        )
    }

    @Test
    fun themeModeTogglesBetweenDarkAndLight() {
        assertEquals(ThemeMode.LIGHT, ThemeMode.DARK.toggle())
        assertEquals(ThemeMode.DARK, ThemeMode.LIGHT.toggle())
    }

    @Test
    fun defaultGeneratorUsesStrongDefaults() {
        val opts = defaultGeneratorOptions()
        assertEquals(20u, opts.length)
        assertTrue(opts.upper)
        assertTrue(opts.lower)
        assertTrue(opts.digits)
        assertTrue(opts.symbols)
    }

    @Test
    fun errorFormatterPreservesFallbackMessages() {
        assertEquals(
            "Custom failure",
            VaultRepository.formatError(IllegalStateException("Custom failure")),
        )
        assertEquals(
            "Unexpected vault error.",
            VaultRepository.formatError(RuntimeException("")),
        )
    }
}
