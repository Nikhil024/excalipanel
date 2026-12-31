// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.annotation.JsonEnumDefaultValue;
import com.fasterxml.jackson.annotation.JsonValue;

public enum ExportFormat {
    PDF("pdf"),
    HTML("html"),
    MARKDOWN("markdown"),
    OBJECTS_CSV("objects-csv"),
    CONNECTIONS_CSV("connections-csv"),
    CONTRACTS_CSV("contracts-csv"),
    CHANNELS_CSV("channels-csv"),
    DEPENDENCIES("dependencies"),
    JSON("json"),
    YAML("yaml"),
    BY_HAND("by-hand"),
    STRUCTURIZR("structurizr"),
    EXCALIPANEL("excalipanel"),
    LLMS("llms"),
    /** Something that this version of the client doesn't know yet. It can't be sent. */
    @JsonEnumDefaultValue
    UNKNOWN_TO_CLIENT("unknown-to-client");

    private final String word;

    ExportFormat(String word) {
        this.word = word;
    }

    /** As it's written in JSON. */
    @JsonValue
    public String word() {
        return word;
    }
}
