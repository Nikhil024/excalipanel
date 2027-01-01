// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What tasks.list can be asked with. */
public final class TasksListQuery extends Thing {
    public Boolean done() {
        return read("done", Boolean.class);
    }

    public TasksListQuery done(Boolean value) {
        put("done", value);
        return this;
    }

    public String object() {
        return read("object", String.class);
    }

    public TasksListQuery object(String value) {
        put("object", value);
        return this;
    }

    /** Whose they are, by the id of the person. */
    public String to() {
        return read("to", String.class);
    }

    public TasksListQuery to(String value) {
        put("to", value);
        return this;
    }

    /** Only those until this day, such as 2027-01-31. */
    public String until() {
        return read("until", String.class);
    }

    public TasksListQuery until(String value) {
        put("until", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public TasksListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public TasksListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
