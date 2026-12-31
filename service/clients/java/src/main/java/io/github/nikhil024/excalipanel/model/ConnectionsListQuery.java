// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What connections.list can be asked with. */
public final class ConnectionsListQuery extends Thing {
    /** One that either end is in. */
    public String domain() {
        return read("domain", String.class);
    }

    public ConnectionsListQuery domain(String value) {
        put("domain", value);
        return this;
    }

    /** What it's called where it was imported from. */
    public String externalId() {
        return read("externalId", String.class);
    }

    public ConnectionsListQuery externalId(String value) {
        put("externalId", value);
        return this;
    }

    /** The object it starts from, or what that is in. */
    public String from() {
        return read("from", String.class);
    }

    public ConnectionsListQuery from(String value) {
        put("from", value);
        return this;
    }

    /** What an app that looks at code calls it. */
    public String handle() {
        return read("handle", String.class);
    }

    public ConnectionsListQuery handle(String value) {
        put("handle", value);
        return this;
    }

    /** A label that it has, as `name` or `name:value`. */
    public String label() {
        return read("label", String.class);
    }

    public ConnectionsListQuery label(String value) {
        put("label", value);
        return this;
    }

    /** What kind of a connection it is. */
    public Relation relation() {
        return read("relation", Relation.class);
    }

    public ConnectionsListQuery relation(Relation value) {
        put("relation", value);
        return this;
    }

    public Status status() {
        return read("status", Status.class);
    }

    public ConnectionsListQuery status(Status value) {
        put("status", value);
        return this;
    }

    public String tag() {
        return read("tag", String.class);
    }

    public ConnectionsListQuery tag(String value) {
        put("tag", value);
        return this;
    }

    public String technology() {
        return read("technology", String.class);
    }

    public ConnectionsListQuery technology(String value) {
        put("technology", value);
        return this;
    }

    /** Words in its name, or in that of what it connects. */
    public String text() {
        return read("text", String.class);
    }

    public ConnectionsListQuery text(String value) {
        put("text", value);
        return this;
    }

    /** The object it leads to, or what that is in. */
    public String to() {
        return read("to", String.class);
    }

    public ConnectionsListQuery to(String value) {
        put("to", value);
        return this;
    }

    /** What it goes through. */
    public String via() {
        return read("via", String.class);
    }

    public ConnectionsListQuery via(String value) {
        put("via", value);
        return this;
    }

    /** An object that either end is, or is in. */
    public String within() {
        return read("within", String.class);
    }

    public ConnectionsListQuery within(String value) {
        put("within", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public ConnectionsListQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** A version, which can only be looked at. */
    public String version() {
        return read("version", String.class);
    }

    public ConnectionsListQuery version(String value) {
        put("version", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public ConnectionsListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public ConnectionsListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
