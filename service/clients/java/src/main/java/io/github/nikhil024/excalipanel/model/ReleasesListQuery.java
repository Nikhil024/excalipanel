// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What releases.list can be asked with. */
public final class ReleasesListQuery extends Thing {
    /** The id of an environment. */
    public String environment() {
        return read("environment", String.class);
    }

    public ReleasesListQuery environment(String value) {
        put("environment", value);
        return this;
    }

    /** Those that brought this object, by its id. */
    public String object() {
        return read("object", String.class);
    }

    public ReleasesListQuery object(String value) {
        put("object", value);
        return this;
    }

    public ReleaseStatus status() {
        return read("status", ReleaseStatus.class);
    }

    public ReleasesListQuery status(ReleaseStatus value) {
        put("status", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public ReleasesListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public ReleasesListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
