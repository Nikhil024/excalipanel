// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.annotation.JsonEnumDefaultValue;
import com.fasterxml.jackson.annotation.JsonValue;

public enum FoundKind {
    DOMAIN("domain"),
    OBJECT("object"),
    CONNECTION("connection"),
    DIAGRAM("diagram"),
    FLOW("flow"),
    DECISION("decision"),
    CONTRACT("contract"),
    CHANNEL("channel"),
    DOCUMENT("document"),
    STEP("step"),
    ENVIRONMENT("environment"),
    /** Something that this version of the client doesn't know yet. It can't be sent. */
    @JsonEnumDefaultValue
    UNKNOWN_TO_CLIENT("unknown-to-client");

    private final String word;

    FoundKind(String word) {
        this.word = word;
    }

    /** As it's written in JSON. */
    @JsonValue
    public String word() {
        return word;
    }
}
