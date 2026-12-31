// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What diagrams.thumbnails can be asked with. */
public final class DiagramsThumbnailsQuery extends Thing {
    public String domain() {
        return read("domain", String.class);
    }

    public DiagramsThumbnailsQuery domain(String value) {
        put("domain", value);
        return this;
    }

    /** What a deployment diagram shows. */
    public String environment() {
        return read("environment", String.class);
    }

    public DiagramsThumbnailsQuery environment(String value) {
        put("environment", value);
        return this;
    }

    /** The group it's listed in. */
    public String group() {
        return read("group", String.class);
    }

    public DiagramsThumbnailsQuery group(String value) {
        put("group", value);
        return this;
    }

    /** With `true` those of the same scope and the same group come together, in the order that the app has them in. Else it goes by name. */
    public Boolean grouped() {
        return read("grouped", Boolean.class);
    }

    public DiagramsThumbnailsQuery grouped(Boolean value) {
        put("grouped", value);
        return this;
    }

    public Level level() {
        return read("level", Level.class);
    }

    public DiagramsThumbnailsQuery level(Level value) {
        put("level", value);
        return this;
    }

    /** An object that's on it. */
    public String object() {
        return read("object", String.class);
    }

    public DiagramsThumbnailsQuery object(String value) {
        put("object", value);
        return this;
    }

    /** What it looks into: an object, or a domain. */
    public String scope() {
        return read("scope", String.class);
    }

    public DiagramsThumbnailsQuery scope(String value) {
        put("scope", value);
        return this;
    }

    /** Words in the name or the description. */
    public String text() {
        return read("text", String.class);
    }

    public DiagramsThumbnailsQuery text(String value) {
        put("text", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public DiagramsThumbnailsQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** A version, which can only be looked at. */
    public String version() {
        return read("version", String.class);
    }

    public DiagramsThumbnailsQuery version(String value) {
        put("version", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public DiagramsThumbnailsQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public DiagramsThumbnailsQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
