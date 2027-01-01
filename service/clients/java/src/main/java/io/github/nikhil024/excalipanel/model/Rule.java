// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.annotation.JsonEnumDefaultValue;
import com.fasterxml.jackson.annotation.JsonValue;

/** What's looked for. */
public enum Rule {
    MANY_IN("many-in"),
    MANY_OUT("many-out"),
    NO_DESCRIPTION("no-description"),
    RING("ring"),
    SINGLE_POINT("single-point"),
    OUTSIDE_AT_DATA("outside-at-data"),
    STILL_NEEDED("still-needed"),
    SHARED_STORE("shared-store"),
    MANY_IN_ALL("many-in-all"),
    ALONE("alone"),
    ALMOST_THE_SAME("almost-the-same"),
    NOBODY_CONSUMES("nobody-consumes"),
    NOBODY_PRODUCES("nobody-produces"),
    /** Something that this version of the client doesn't know yet. It can't be sent. */
    @JsonEnumDefaultValue
    UNKNOWN_TO_CLIENT("unknown-to-client");

    private final String word;

    Rule(String word) {
        this.word = word;
    }

    /** As it's written in JSON. */
    @JsonValue
    public String word() {
        return word;
    }
}
