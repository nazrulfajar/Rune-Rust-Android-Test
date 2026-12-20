package dev.rune

import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.media.MediaPlayer
import android.os.Build

// Keep framework classes introduced in Oreo out of the player field descriptors.
internal interface PlaybackFocus {
    fun request(manager: AudioManager): Int
    fun abandon(manager: AudioManager)
}

@Suppress("DEPRECATION")
private class LegacyFocus(
    private val listener: AudioManager.OnAudioFocusChangeListener
) : PlaybackFocus {
    override fun request(manager: AudioManager) =
        manager.requestAudioFocus(listener, AudioManager.STREAM_MUSIC, AudioManager.AUDIOFOCUS_GAIN)

    override fun abandon(manager: AudioManager) {
        manager.abandonAudioFocus(listener)
    }
}

@android.annotation.TargetApi(26)
private class OreoFocus(
    listener: AudioManager.OnAudioFocusChangeListener,
    attributes: AudioAttributes
) : PlaybackFocus {
    private val token = AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
        .setAudioAttributes(attributes)
        .setWillPauseWhenDucked(false)
        .setOnAudioFocusChangeListener(listener)
        .build()

    override fun request(manager: AudioManager) = manager.requestAudioFocus(token)

    override fun abandon(manager: AudioManager) {
        manager.abandonAudioFocusRequest(token)
    }
}

internal fun playbackFocus(
    listener: AudioManager.OnAudioFocusChangeListener,
    attributes: AudioAttributes
): PlaybackFocus = if (Build.VERSION.SDK_INT >= 26) OreoFocus(listener, attributes)
                   else LegacyFocus(listener)

internal fun MediaPlayer.seekCompat(ms: Long, mode: Int) {
    if (Build.VERSION.SDK_INT >= 26) seekTo(ms, mode)
    else seekTo(ms.coerceIn(0L, Int.MAX_VALUE.toLong()).toInt())
}