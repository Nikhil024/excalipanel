// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.annotation.JsonEnumDefaultValue;
import com.fasterxml.jackson.annotation.JsonValue;

public enum ObjectKind {
    ACTOR("actor"),
    SYSTEM("system"),
    APP("app"),
    STORE("store"),
    COMPONENT("component"),
    GROUP("group"),
    ROOT("root"),
    CODE("code"),
    NODE("node"),
    INFRASTRUCTURE("infrastructure"),
    INSTANCE("instance"),
    /** Something that this version of the client doesn't know yet. It can't be sent. */
    @JsonEnumDefaultValue
    UNKNOWN_TO_CLIENT("unknown-to-client");

    private final String word;

    ObjectKind(String word) {
        this.word = word;
    }

    /** As it's written in JSON. */
    @JsonValue
    public String word() {
        return word;
    }
}
