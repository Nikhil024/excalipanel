// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A record that the draft changes. */
public final class DraftChange extends Thing {
    public List<FieldChange> fields() {
        return readList("fields", FieldChange.class);
    }

    public DraftChange fields(List<FieldChange> value) {
        put("fields", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public DraftChange id(String value) {
        put("id", value);
        return this;
    }

    public String kind() {
        return read("kind", String.class);
    }

    public DraftChange kind(String value) {
        put("kind", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public DraftChange name(String value) {
        put("name", value);
        return this;
    }

    public ChangeKind what() {
        return read("what", ChangeKind.class);
    }

    public DraftChange what(ChangeKind value) {
        put("what", value);
        return this;
    }
}
