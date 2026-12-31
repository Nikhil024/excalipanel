// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What objects.list can be asked with. */
public final class ObjectsListQuery extends Thing {
    public String domain() {
        return read("domain", String.class);
    }

    public ObjectsListQuery domain(String value) {
        put("domain", value);
        return this;
    }

    /** Where it runs, for nodes and what's on them. */
    public String environment() {
        return read("environment", String.class);
    }

    public ObjectsListQuery environment(String value) {
        put("environment", value);
        return this;
    }

    public Boolean external() {
        return read("external", Boolean.class);
    }

    public ObjectsListQuery external(Boolean value) {
        put("external", value);
        return this;
    }

    /** What it's called where it was imported from. */
    public String externalId() {
        return read("externalId", String.class);
    }

    public ObjectsListQuery externalId(String value) {
        put("externalId", value);
        return this;
    }

    /** What an app that looks at code calls it. */
    public String handle() {
        return read("handle", String.class);
    }

    public ObjectsListQuery handle(String value) {
        put("handle", value);
        return this;
    }

    /** A label that it has, as `name` or `name:value`. */
    public String label() {
        return read("label", String.class);
    }

    public ObjectsListQuery label(String value) {
        put("label", value);
        return this;
    }

    /** What it's an instance of. */
    public String of() {
        return read("of", String.class);
    }

    public ObjectsListQuery of(String value) {
        put("of", value);
        return this;
    }

    /** What it's directly in. */
    public String parent() {
        return read("parent", String.class);
    }

    public ObjectsListQuery parent(String value) {
        put("parent", value);
        return this;
    }

    public Status status() {
        return read("status", Status.class);
    }

    public ObjectsListQuery status(Status value) {
        put("status", value);
        return this;
    }

    /** What kind of an app, a store, code or a node it is. */
    public Subtype subtype() {
        return read("subtype", Subtype.class);
    }

    public ObjectsListQuery subtype(Subtype value) {
        put("subtype", value);
        return this;
    }

    public String tag() {
        return read("tag", String.class);
    }

    public ObjectsListQuery tag(String value) {
        put("tag", value);
        return this;
    }

    public String team() {
        return read("team", String.class);
    }

    public ObjectsListQuery team(String value) {
        put("team", value);
        return this;
    }

    public String technology() {
        return read("technology", String.class);
    }

    public ObjectsListQuery technology(String value) {
        put("technology", value);
        return this;
    }

    /** Words in its name or caption. */
    public String text() {
        return read("text", String.class);
    }

    public ObjectsListQuery text(String value) {
        put("text", value);
        return this;
    }

    public ObjectKind type() {
        return read("type", ObjectKind.class);
    }

    public ObjectsListQuery type(ObjectKind value) {
        put("type", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public ObjectsListQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** A version, which can only be looked at. */
    public String version() {
        return read("version", String.class);
    }

    public ObjectsListQuery version(String value) {
        put("version", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public ObjectsListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public ObjectsListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
