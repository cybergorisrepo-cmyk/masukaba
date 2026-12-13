# kotlinx.serialization: keep generated serializers for our model classes.
-keepattributes *Annotation*, InnerClasses
-keepclassmembers class com.koolhippo.masukaba.** {
    *** Companion;
}
-keepclasseswithmembers class com.koolhippo.masukaba.** {
    kotlinx.serialization.KSerializer serializer(...);
}
