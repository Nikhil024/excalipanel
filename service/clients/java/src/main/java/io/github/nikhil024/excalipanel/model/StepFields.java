// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A step. Which fields it has depends on its kind. Ids that are missing are made here. */
public final class StepFields extends Thing {
    /** For a message: what it goes along. If it doesn't say `from` and `to`, it goes as the connection does. */
    public String connection() {
        return read("connection", String.class);
    }

    public StepFields connection(String value) {
        put("connection", value);
        return this;
    }

    /** Markdown. */
    public String detail() {
        return read("detail", String.class);
    }

    public StepFields detail(String value) {
        put("detail", value);
        return this;
    }

    /** For `subflow`: the flow that's told here. */
    public String flow() {
        return read("flow", String.class);
    }

    public StepFields flow(String value) {
        put("flow", value);
        return this;
    }

    public String from() {
        return read("from", String.class);
    }

    public StepFields from(String value) {
        put("from", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public StepFields id(String value) {
        put("id", value);
        return this;
    }

    public StepWord kind() {
        return read("kind", StepWord.class);
    }

    public StepFields kind(StepWord value) {
        put("kind", value);
        return this;
    }

    /** For a process: the object that it happens in. */
    public String object() {
        return read("object", String.class);
    }

    public StepFields object(String value) {
        put("object", value);
        return this;
    }

    /** For a choice (`alternate`) and for what happens at once (`parallel`). */
    public List<PathFields> paths() {
        return readList("paths", PathFields.class);
    }

    public StepFields paths(List<PathFields> value) {
        put("paths", value);
        return this;
    }

    /** For a message: whether it's an answer. */
    public Boolean response() {
        return read("response", Boolean.class);
    }

    public StepFields response(Boolean value) {
        put("response", value);
        return this;
    }

    public String title() {
        return read("title", String.class);
    }

    public StepFields title(String value) {
        put("title", value);
        return this;
    }

    public String to() {
        return read("to", String.class);
    }

    public StepFields to(String value) {
        put("to", value);
        return this;
    }
}
