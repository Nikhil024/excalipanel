// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A file that's attached to a document. What's in it is among the files of the project, under the same id. */
public final class Attachment extends Thing {
    public String name() {
        return read("name", String.class);
    }

    public Attachment name(String value) {
        put("name", value);
        return this;
    }

    /** In bytes. */
    public Long size() {
        return read("size", Long.class);
    }

    public Attachment size(Long value) {
        put("size", value);
        return this;
    }
}
