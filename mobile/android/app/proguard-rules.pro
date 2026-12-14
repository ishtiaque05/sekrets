# UniFFI & JNA rules for release builds
-keep class com.sun.jna.** { *; }
-keepclassmembers class * extends com.sun.jna.** { *; }
-dontwarn com.sun.jna.**

-keep class uniffi.sekrets_ffi.** { *; }
-keepclassmembers class uniffi.sekrets_ffi.** { *; }
-dontwarn uniffi.sekrets_ffi.**
