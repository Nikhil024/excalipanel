// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.annotation.JsonEnumDefaultValue;
import com.fasterxml.jackson.annotation.JsonValue;

/** A number that a landscape has of its own. */
public enum TileMeasure {
    OBJECTS("objects"),
    CONNECTIONS("connections"),
    HOW_OFTEN("how-often"),
    LEAD_TIME("lead-time"),
    FAILURE_RATE("failure-rate"),
    TIME_TO_RIGHT("time-to-right"),
    FINDINGS("findings"),
    BROKEN_RULES("broken-rules"),
    IN_CODE("in-code"),
    TASKS("tasks"),
    RUNS("runs"),
    READY("ready"),
    /** Something that this version of the client doesn't know yet. It can't be sent. */
    @JsonEnumDefaultValue
    UNKNOWN_TO_CLIENT("unknown-to-client");

    private final String word;

    TileMeasure(String word) {
        this.word = word;
    }

    /** As it's written in JSON. */
    @JsonValue
    public String word() {
        return word;
    }
}
