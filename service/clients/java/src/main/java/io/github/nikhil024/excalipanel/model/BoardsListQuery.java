// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What boards.list can be asked with. */
public final class BoardsListQuery extends Thing {
    /** Only those in this folder. */
    public String folder() {
        return read("folder", String.class);
    }

    public BoardsListQuery folder(String value) {
        put("folder", value);
        return this;
    }

    /** Only those in this landscape. */
    public String landscape() {
        return read("landscape", String.class);
    }

    public BoardsListQuery landscape(String value) {
        put("landscape", value);
        return this;
    }

    /** `name`, or `changed` for what was changed last first. By name if nothing is said. */
    public Sort sort() {
        return read("sort", Sort.class);
    }

    public BoardsListQuery sort(Sort value) {
        put("sort", value);
        return this;
    }

    /** Words in the name. */
    public String text() {
        return read("text", String.class);
    }

    public BoardsListQuery text(String value) {
        put("text", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public BoardsListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public BoardsListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
