// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What diagramGroups.list can be asked with. */
public final class DiagramGroupsListQuery extends Thing {
    /** What their diagrams look into: an object, or a domain. */
    public String scope() {
        return read("scope", String.class);
    }

    public DiagramGroupsListQuery scope(String value) {
        put("scope", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public DiagramGroupsListQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** A version, which can only be looked at. */
    public String version() {
        return read("version", String.class);
    }

    public DiagramGroupsListQuery version(String value) {
        put("version", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public DiagramGroupsListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public DiagramGroupsListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
