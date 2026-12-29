// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.annotation.JsonEnumDefaultValue;
import com.fasterxml.jackson.annotation.JsonValue;

/** What kind of thing was done. Most are called as in the history of the app. */
public enum Done {
    EDIT("edit"),
    UNDO("undo"),
    REDO("redo"),
    OTHER("other"),
    CREATE("create"),
    DELETE("delete"),
    MERGE("merge"),
    REVERT("revert"),
    VERSION("version"),
    DRAFT("draft"),
    PROPOSE("propose"),
    ARCHIVE("archive"),
    REOPEN("reopen"),
    DESCRIBE("describe"),
    PLAN("plan"),
    /** Something that this version of the client doesn't know yet. It can't be sent. */
    @JsonEnumDefaultValue
    UNKNOWN_TO_CLIENT(null);

    private final String word;

    Done(String word) {
        this.word = word;
    }

    /** As it's written in JSON. */
    @JsonValue
    public String word() {
        if (word == null) {
            throw new IllegalStateException("There's no word for this");
        }
        return word;
    }
}
