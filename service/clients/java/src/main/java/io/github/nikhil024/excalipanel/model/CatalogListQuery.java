// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What catalog.list can be asked with. */
public final class CatalogListQuery extends Thing {
    public String category() {
        return read("category", String.class);
    }

    public CatalogListQuery category(String value) {
        put("category", value);
        return this;
    }

    public TechnologySource source() {
        return read("source", TechnologySource.class);
    }

    public CatalogListQuery source(TechnologySource value) {
        put("source", value);
        return this;
    }

    /** Words in its name, category or description. */
    public String text() {
        return read("text", String.class);
    }

    public CatalogListQuery text(String value) {
        put("text", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public CatalogListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public CatalogListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
