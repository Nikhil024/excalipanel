// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something that has to be decided before a draft can be merged. */
public final class DraftConflict extends Thing {
    /** What it was when the draft was started, with `both`. */
    public JsonNode base() {
        return node("base");
    }

    public DraftConflict base(JsonNode value) {
        put("base", value);
        return this;
    }

    public JsonNode draft() {
        return node("draft");
    }

    public DraftConflict draft(JsonNode value) {
        put("draft", value);
        return this;
    }

    /** Empty if it's about all of it. */
    public String field() {
        return read("field", String.class);
    }

    public DraftConflict field(String value) {
        put("field", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public DraftConflict id(String value) {
        put("id", value);
        return this;
    }

    public String kind() {
        return read("kind", String.class);
    }

    public DraftConflict kind(String value) {
        put("kind", value);
        return this;
    }

    public JsonNode latest() {
        return node("latest");
    }

    public DraftConflict latest(JsonNode value) {
        put("latest", value);
        return this;
    }

    /** With `invalid`, in words. */
    public String message() {
        return read("message", String.class);
    }

    public DraftConflict message(String value) {
        put("message", value);
        return this;
    }

    /** What it's called. */
    public String name() {
        return read("name", String.class);
    }

    public DraftConflict name(String value) {
        put("name", value);
        return this;
    }

    /** What was chosen. Missing if it's still to be decided. */
    public DraftSide take() {
        return read("take", DraftSide.class);
    }

    public DraftConflict take(DraftSide value) {
        put("take", value);
        return this;
    }

    public ConflictReason why() {
        return read("why", ConflictReason.class);
    }

    public DraftConflict why(ConflictReason value) {
        put("why", value);
        return this;
    }
}
