// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A comment that somebody has something to do about. */
public final class TaskInfo extends Thing {
    /** What it's on is called this. */
    public String about() {
        return read("about", String.class);
    }

    public TaskInfo about(String value) {
        put("about", value);
        return this;
    }

    /** The id of the comment. */
    public String comment() {
        return read("comment", String.class);
    }

    public TaskInfo comment(String value) {
        put("comment", value);
        return this;
    }

    public String diagram() {
        return read("diagram", String.class);
    }

    public TaskInfo diagram(String value) {
        put("diagram", value);
        return this;
    }

    public Boolean done() {
        return read("done", Boolean.class);
    }

    public TaskInfo done(Boolean value) {
        put("done", value);
        return this;
    }

    public String object() {
        return read("object", String.class);
    }

    public TaskInfo object(String value) {
        put("object", value);
        return this;
    }

    public Task task() {
        return read("task", Task.class);
    }

    public TaskInfo task(Task value) {
        put("task", value);
        return this;
    }

    public String text() {
        return read("text", String.class);
    }

    public TaskInfo text(String value) {
        put("text", value);
        return this;
    }
}
