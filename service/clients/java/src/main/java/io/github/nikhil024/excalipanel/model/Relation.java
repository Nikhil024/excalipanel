// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.annotation.JsonEnumDefaultValue;
import com.fasterxml.jackson.annotation.JsonValue;

/** The kinds of connections. Each is a word that stands between what it starts from and what it leads to. */
public enum Relation {
    USES("uses"),
    CALLS("calls"),
    READS_FROM("reads-from"),
    WRITES_TO("writes-to"),
    SENDS_TO("sends-to"),
    RECEIVES_FROM("receives-from"),
    PUBLISHES_TO("publishes-to"),
    CONSUMES_FROM("consumes-from"),
    DEPENDS_ON("depends-on"),
    IMPLEMENTS("implements"),
    EXTENDS("extends"),
    READS_AND_WRITES("reads-and-writes"),
    /** Something that this version of the client doesn't know yet. It can't be sent. */
    @JsonEnumDefaultValue
    UNKNOWN_TO_CLIENT("unknown-to-client");

    private final String word;

    Relation(String word) {
        this.word = word;
    }

    /** As it's written in JSON. */
    @JsonValue
    public String word() {
        return word;
    }
}
