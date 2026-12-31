// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.annotation.JsonEnumDefaultValue;
import com.fasterxml.jackson.annotation.JsonValue;

/** What somebody says after looking at a proposal. */
public enum ReviewVerdict {
    APPROVE("approve"),
    ASK_FOR_CHANGES("ask-for-changes"),
    COMMENT("comment"),
    /** Something that this version of the client doesn't know yet. It can't be sent. */
    @JsonEnumDefaultValue
    UNKNOWN_TO_CLIENT("unknown-to-client");

    private final String word;

    ReviewVerdict(String word) {
        this.word = word;
    }

    /** As it's written in JSON. */
    @JsonValue
    public String word() {
        return word;
    }
}
