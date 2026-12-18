package com.magi.projection.remote

import android.os.Bundle
import android.view.KeyEvent
import android.view.WindowManager
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
  private var page: WebView? = null

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
  }

  override fun onWebViewCreate(webView: WebView) {
    page = webView
  }

  override fun onKeyDown(keyCode: Int, event: KeyEvent): Boolean {
    val key = when (keyCode) {
      KeyEvent.KEYCODE_VOLUME_UP -> "PageUp"
      KeyEvent.KEYCODE_VOLUME_DOWN -> "PageDown"
      else -> null
    }
    val webView = page
    if (key == null || webView == null) return super.onKeyDown(keyCode, event)
    webView.evaluateJavascript("document.dispatchEvent(new KeyboardEvent('keydown', { key: '$key' }))", null)
    return true
  }

  override fun onKeyUp(keyCode: Int, event: KeyEvent): Boolean {
    if (keyCode == KeyEvent.KEYCODE_VOLUME_UP || keyCode == KeyEvent.KEYCODE_VOLUME_DOWN) return true
    return super.onKeyUp(keyCode, event)
  }
}
