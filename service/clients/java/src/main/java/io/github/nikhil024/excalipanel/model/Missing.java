// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.annotation.JsonEnumDefaultValue;
import com.fasterxml.jackson.annotation.JsonValue;

/** Why there's no number. */
public enum Missing {
    NO_RELEASES("no-releases"),
    NONE_IN_TIME("none-in-time"),
    NO_COMMITS("no-commits"),
    NOTHING_FAILED("nothing-failed"),
    NOT_RIGHT_YET("not-right-yet"),
    /** Something that this version of the client doesn't know yet. It can't be sent. */
    @JsonEnumDefaultValue
    UNKNOWN_TO_CLIENT("unknown-to-client");

    private final String word;

    Missing(String word) {
        this.word = word;
    }

    /** As it's written in JSON. */
    @JsonValue
    public String word() {
        return word;
    }
}
